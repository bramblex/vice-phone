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
// V3 adds an independent, expiring count. No reminder text, IDs or pointers cross processes.
const REMINDER_CELL: usize = MAX + 2;
// Control lifetime belongs to Larp. Neither heartbeat nor frame expiry changes this word.
const MODE_CELL: usize = REMINDER_CELL + 1;
const NATIVE: u64 = 1;
const VICE: u64 = 2;
const VICE_APP: u64 = 3;
const WEATHER_CELL: usize = MODE_CELL + 1;
const BYTES: usize = (WEATHER_CELL + 1) * 8;
const COUNT_TTL_MS: u32 = 1000;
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
        let name: Vec<_> = format!("Local\\VicePhone.Apps.4.{pid}\0")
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
                link.cell(MODE_CELL).store(0, Ordering::Release);
                link.cell(1).store(0, Ordering::Release);
                link.cell(REMINDER_CELL).store(0, Ordering::Release);
                link.cell(WEATHER_CELL).store(0, Ordering::Release);
            }
            Some(link)
        }
    }
    pub fn word(&self) -> &AtomicU64 {
        // SAFETY: mapping lifetime is tied to self. Both peers use aligned atomic accesses only.
        unsafe { &*(self.0 as *const AtomicU64) }
    }
    fn cell(&self, n: usize) -> &AtomicU64 {
        assert!(n <= WEATHER_CELL);
        // SAFETY: both sides map BYTES and use aligned 64-bit atomic cells.
        unsafe { &*((self.0 as *const AtomicU64).add(n)) }
    }
    pub fn selected(&self) -> Option<bool> {
        match self.cell(MODE_CELL).load(Ordering::Acquire) {
            NATIVE => Some(false),
            VICE | VICE_APP => Some(true),
            _ => None,
        }
    }

    pub fn initialize_mode(&self, vice: bool) {
        let _ = self.cell(MODE_CELL).compare_exchange(
            0, if vice { VICE } else { NATIVE }, Ordering::AcqRel, Ordering::Acquire);
    }

    pub fn select(&self, vice: bool) {
        self.cell(MODE_CELL).store(if vice { VICE } else { NATIVE }, Ordering::Release);
    }

    pub fn app_active(&self) -> bool {
        self.cell(MODE_CELL).load(Ordering::Acquire) == VICE_APP
    }

    pub fn set_app_active(&self, active: bool) {
        let (from, to) = if active { (VICE, VICE_APP) } else { (VICE_APP, VICE) };
        // Never reverse a concurrent native selection.
        let _ = self.cell(MODE_CELL).compare_exchange(from, to, Ordering::AcqRel, Ordering::Acquire);
    }

    // One atomic snapshot: low 32 bits are count + 1 (zero means unavailable).
    // Upper bits are the sample time in milliseconds, modulo 2^32.
    pub fn publish_reminder_count(&self, count: Option<u32>, at_ms: u64) {
        let value = count.and_then(|n| n.checked_add(1))
            .map_or(0, |n| (at_ms << 32) | u64::from(n));
        self.cell(REMINDER_CELL).store(value, Ordering::Release);
    }
    pub fn reminder_count(&self, at_ms: u64) -> Option<u32> {
        let value = self.cell(REMINDER_CELL).load(Ordering::Acquire);
        if (at_ms as u32).wrapping_sub((value >> 32) as u32) > COUNT_TTL_MS {
            return None;
        }
        (value as u32).checked_sub(1)
    }

    // One snapshot: 32-bit native icon, signed Celsius and a wrapping 24-bit time.
    pub fn publish_weather(&self, sample: Option<(u32, i8)>, at_ms: u64) {
        let word = sample.map_or(0, |(icon, c)| {
            (at_ms << 40) | (u64::from(c as u8) << 32) | u64::from(icon)
        });
        self.cell(WEATHER_CELL).store(word, Ordering::Release);
    }

    pub fn weather(&self, at_ms: u64) -> Option<(u32, i8)> {
        let word = self.cell(WEATHER_CELL).load(Ordering::Acquire);
        let age = at_ms.wrapping_sub(word >> 40) & 0xff_ffff;
        let icon = word as u32;
        (icon != 0 && age <= u64::from(COUNT_TTL_MS)).then_some((icon, (word >> 32) as i8))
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

#[cfg(test)]
#[test]
fn whatup_reminder_snapshot_distinguishes_empty_missing_and_expired() {
    let pid = std::process::id() ^ 0x2000_0000;
    let writer = Link::map(pid, true).unwrap();
    let reader = Link::map(pid, false).unwrap();
    let t = u64::from(u32::MAX) - 5;
    assert_eq!(reader.reminder_count(t), None);
    for n in [0, 1, 7, 0] {
        writer.publish_reminder_count(Some(n), t);
        writer.publish(&[u64::from(SMS_ID) | (1 << 32)]);
        assert_eq!(reader.reminder_count(t + 20), Some(n));
        assert_eq!(reader.reminder_count(t + 1001), None);
        assert_eq!(reader.catalog().unwrap().len(), 1);
    }
    writer.publish_reminder_count(None, t);
    assert_eq!(reader.reminder_count(t), None);
}

#[cfg(test)]
#[test]
fn whatup_selection_survives_writer_loss_and_reconnect() {
    let pid = std::process::id() ^ 0x1000_0000;
    let game = Link::map(pid, true).unwrap();
    assert_eq!(game.selected(), None);
    game.initialize_mode(true);
    let host = Link::map(pid, false).unwrap();
    host.set_app_active(true);
    assert!(game.app_active());
    drop(host);
    assert_eq!(game.selected(), Some(true));
    game.select(false);
    let host = Link::map(pid, false).unwrap();
    host.initialize_mode(true);
    host.set_app_active(true);
    assert_eq!(host.selected(), Some(false));
    game.select(true);
    assert_eq!(host.selected(), Some(true));
    assert!(!host.app_active());
}

#[cfg(test)]
#[test]
fn whatup_weather_expires_and_preserves_signed_celsius() {
    let pid = std::process::id() ^ 0x4000_0000;
    let writer = Link::map(pid, true).unwrap();
    let reader = Link::map(pid, false).unwrap();
    let t = (1 << 24) - 2;
    assert_eq!(reader.weather(t), None);
    for c in [-3, 0, 28] {
        let sample = Some((0xf80df1e8, c));
        writer.publish_weather(sample, t);
        assert_eq!(reader.weather(t + 10), sample);
        assert_eq!(reader.weather(t + 1001), None);
    }
    writer.publish_weather(None, t);
    assert_eq!(reader.weather(t), None);
}
