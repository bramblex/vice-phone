//! Process-scoped, one outstanding native phone request. No game pointers or user data.
use std::sync::atomic::{AtomicU64, Ordering};
use windows_sys::Win32::{Foundation::*, System::Memory::*};

pub const REQUEST: u64 = 1;
pub const FOCUS: u64 = 2;
pub const LAUNCH: u64 = 3;
pub const OPEN: u64 = 4;
pub const DONE: u64 = 5;
pub const FAILED: u64 = 6;
pub const LIMIT: u64 = 2000;

pub fn now() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default()
        .as_millis() as u64
}

// One atomic command: 29-bit millisecond time, 32-bit stock ID and 3-bit phase.
// Wrapping subtraction keeps the short expiry valid across a timer rollover.
pub const REMINDERS: u32 = u32::MAX;
pub const SMS_ID: u32 = 0xde4c1007;
pub const MAX: usize = 128;
const BYTES: usize = (MAX + 2) * 8;
pub fn request(id: u32) -> u64 {
    (now() << 35) | ((id as u64) << 3) | REQUEST
}
pub fn app(v: u64) -> u32 {
    (v >> 3) as u32
}
pub fn fresh(v: u64) -> bool {
    (now().wrapping_sub(v >> 35) & ((1 << 29) - 1)) < LIMIT
}

pub struct Link(usize, usize);
impl Link {
    pub fn map(pid: u32, create: bool) -> Option<Self> {
        let name: Vec<_> = format!("Local\\VicePhone.Apps.2.{pid}\0")
            .encode_utf16()
            .collect();
        // SAFETY: nul-terminated name, one page-aligned atomic, retained until Drop.
        unsafe {
            let h = if create {
                CreateFileMappingW(
                    INVALID_HANDLE_VALUE,
                    std::ptr::null(),
                    PAGE_READWRITE,
                    0,
                    BYTES as u32,
                    name.as_ptr(),
                )
            } else {
                OpenFileMappingW(FILE_MAP_WRITE | FILE_MAP_READ, 0, name.as_ptr())
            };
            if h.is_null() {
                return None;
            }
            let view = MapViewOfFile(h, FILE_MAP_WRITE | FILE_MAP_READ, 0, 0, BYTES);
            if view.Value.is_null() {
                CloseHandle(h);
                return None;
            }
            let link = Self(view.Value as usize, h as usize);
            if create {
                link.word().store(0, Ordering::Release);
            }
            Some(link)
        }
    }
    pub fn word(&self) -> &AtomicU64 {
        // SAFETY: mapping lifetime is tied to self. Both peers use aligned atomic accesses only.
        unsafe { &*(self.0 as *const AtomicU64) }
    }
    fn cell(&self, n: usize) -> &AtomicU64 {
        assert!(n < MAX + 2);
        // SAFETY: both sides map BYTES and use aligned 64-bit atomic cells.
        unsafe { &*((self.0 as *const AtomicU64).add(n)) }
    }
    // Single UI writer. Rows contain only a stock id and a notification bit.
    pub fn publish(&self, rows: &[u64]) {
        if rows.len() > MAX {
            return;
        }
        let seq = self.cell(1);
        seq.fetch_add(1, Ordering::SeqCst);
        for (i, v) in rows.iter().enumerate() {
            self.cell(i + 2).store(*v, Ordering::SeqCst);
        }
        if rows.len() < MAX {
            self.cell(rows.len() + 2).store(0, Ordering::SeqCst);
        }
        seq.fetch_add(1, Ordering::SeqCst);
    }
    pub fn catalog(&self) -> Option<Vec<u64>> {
        let start = self.cell(1).load(Ordering::SeqCst);
        if start == 0 || start & 1 != 0 {
            return None;
        }
        let v = (0..MAX)
            .map(|i| self.cell(i + 2).load(Ordering::SeqCst))
            .take_while(|x| *x != 0)
            .collect();
        (self.cell(1).load(Ordering::SeqCst) == start).then_some(v)
    }
    pub fn get(&self) -> u64 {
        self.word().load(Ordering::Acquire)
    }
    pub fn advance(&self, old: u64, phase: u64) -> bool {
        self.word()
            .compare_exchange(old, (old & !7) | phase, Ordering::AcqRel, Ordering::Acquire)
            .is_ok()
    }
}
impl Drop for Link {
    fn drop(&mut self) {
        // SAFETY: this view is owned solely by this Link.
        unsafe {
            UnmapViewOfFile(MEMORY_MAPPED_VIEW_ADDRESS {
                Value: self.0 as *mut _,
            });
            CloseHandle(self.1 as _);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn whatup_mailbox_cancellation_invalidates_late_ack() {
        let pid = std::process::id();
        let game = Link::map(pid, true).unwrap();
        let host = Link::map(pid, false).unwrap();
        game.publish(&[SMS_ID as u64, 0x100000033]);
        assert_eq!(host.catalog().unwrap(), vec![SMS_ID as u64, 0x100000033]);
        let req = request(REMINDERS);
        assert!(fresh(req));
        assert_eq!(app(req), REMINDERS);
        host.word().store(req, Ordering::Release);
        assert!(game.advance(req, FOCUS));
        assert!(host.advance(host.get(), FAILED));
        assert!(!game.advance((req & !7) | FOCUS, LAUNCH));
        assert_eq!(host.get() & 7, FAILED);
        assert!(host.advance(host.get(), DONE));
        assert!(LIMIT > 0 && OPEN != DONE);
    }
}
