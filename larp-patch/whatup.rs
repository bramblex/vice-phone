//! Native phone home, apps and reminders, title 1.0.2.1. Object and event layout reference:
//! https://github.com/letilav0/VISE/blob/e447e6cd609ea392f3ad6ba88ffd07c0f780cb84/docs/re-deep/phone-3d-apps-1.0.2.1.md
//! The game's UI thread owns the grid. Only enqueue focus and LaunchFocusedApp;
//! never enqueue a second accept, modify messages, or choose an inbox row.
#[path = "whatup_link.rs"]
mod link;
use larp_loader::callhook::{Regs, hook_entry};
use link::*;
use std::sync::{
    OnceLock,
    atomic::{AtomicUsize, Ordering::*},
};
use windows_sys::Win32::System::{
    Diagnostics::Debug::ReadProcessMemory, Threading::GetCurrentProcess,
};

const HOME: u32 = 0x910d6a0f;
const SMS: u32 = 0xcba665b2;
const CHANNEL: u32 = 0xc44a10d7;
static LINK: OnceLock<Link> = OnceLock::new();
pub(super) fn mode_link() -> Option<&'static Link> {
    LINK.get().filter(|l| l.selected().is_some())
}
static BASE: AtomicUsize = AtomicUsize::new(0);
static PHONE_CHANNEL: AtomicUsize = AtomicUsize::new(0);
static ROOT: AtomicUsize = AtomicUsize::new(0);
static INBOX: AtomicUsize = AtomicUsize::new(0);

/// # Safety
/// Called before the verified title starts, with its mapped base.
pub unsafe fn install(hash: &str, base: usize) {
    if !hash.eq_ignore_ascii_case(super::phone_context::BUILD) {
        return;
    }
    // SAFETY: complete instruction boundaries on this build. Fail closed on drift.
    unsafe {
        for (off, bytes) in [
            (0x44d1120, &[0x48u8, 0x8b, 5, 0x81, 0x38, 0x95, 5, 0xc3][..]),
            (
                0x1b96760,
                &[
                    0x41, 0x57, 0x41, 0x56, 0x41, 0x55, 0x41, 0x54, 0x56, 0x57, 0x55, 0x53, 0x48,
                    0x81, 0xec, 0x78, 1, 0, 0,
                ][..],
            ),
        ] {
            if std::slice::from_raw_parts((base + off) as *const u8, bytes.len()) != bytes {
                tracing::warn!("WhatUp: incompatible phone queue");
                return;
            }
        }
        let prologue = &[0x56, 0x48, 0x83, 0xec, 0x30];
        if let Err(e) = hook_entry(base + 0x44ccee0, prologue, register)
            .and_then(|_| hook_entry(base + 0x44ce460, prologue, unregister))
            .and_then(|_| {
                hook_entry(
                    base + 0x44d1130,
                    &[0x56, 0x57, 0x48, 0x83, 0xec, 0x28],
                    poll,
                )
            })
        {
            tracing::warn!("WhatUp: unavailable: {e}");
            return;
        }
    }
    if let Some(link) = Link::map(std::process::id(), true) {
        BASE.store(base, Release);
        if let Ok(initial) = std::env::var("LARP_PHONE_MODE") {
            link.initialize_mode(initial == "vice");
        }
        let _ = LINK.set(link);
        let _ = larp_core::PHONE_MODE.set(|| LINK.get()?.selected());
        tracing::info!("Vice Phone: native apps ready");
    }
}

// VM objects can move. Read only integers from the current process, rejecting
// short reads and stale or non-canonical pointers, never retaining references.
fn read<T: Default + Copy>(addr: usize) -> Option<T> {
    if !(0x10000..0x800000000000).contains(&addr) {
        return None;
    }
    let mut out = T::default();
    let mut n = 0;
    // SAFETY: call sites use only integers and integer arrays, no invalid bit patterns.
    let ok = unsafe {
        ReadProcessMemory(
            GetCurrentProcess(),
            addr as _,
            std::ptr::from_mut(&mut out).cast(),
            std::mem::size_of::<T>(),
            &mut n,
        )
    };
    (ok != 0 && n == std::mem::size_of::<T>()).then_some(out)
}
fn class(obj: usize) -> Option<u32> {
    let p = read::<usize>(obj)? & 0x00ff_ffff_ffff_ffff;
    read(p + 0x18)
}
unsafe extern "C" fn register(regs: *mut Regs) {
    // SAFETY: callhook supplies the saved Win64 register frame.
    let cell = unsafe { (*regs).rcx as usize };
    let Some([name, obj]) = read::<usize>(cell).and_then(read::<[usize; 2]>) else {
        return;
    };
    if class(obj) == Some(HOME) {
        ROOT.store(obj, Release);
    } else if name as u32 == 0xface6fbe && class(obj) == Some(SMS) {
        INBOX.store(obj, Release);
        larp_core::set_phone_context(false);
        if let Some(l) = LINK.get() {
            let v = l.get();
            if app(v) == SMS_ID && v & 7 == LAUNCH && l.advance(v, OPEN) {
                tracing::info!("WhatUp: native inbox opened");
            }
        }
    }
}
unsafe extern "C" fn unregister(regs: *mut Regs) {
    if ROOT.load(Acquire) == 0 && INBOX.load(Acquire) == 0 {
        return;
    }
    // SAFETY: as in register.
    let cell = unsafe { (*regs).rcx as usize };
    let Some(obj) = read::<usize>(cell).and_then(read::<usize>) else {
        return;
    };
    let kind = class(obj);
    if ROOT.compare_exchange(obj, 0, AcqRel, Acquire).is_ok() {
        larp_core::set_phone_context(false);
    }
    if obj == INBOX.load(Acquire) || kind == Some(SMS) {
        INBOX.store(0, Release);
    }
}
fn channel_of(root: usize) -> Option<usize> {
    if class(root) != Some(HOME) {
        return None;
    }
    let delegate = read::<usize>(root.checked_add(0x18)?)?;
    read(delegate.checked_add(0x28)?)
}

// These six screens keep the base flag at zero even while visible.
// Check both the native app ID and class before reading the derived field.
// Other screens use 0x30 for unrelated data (including object references).
fn screen_active(screen: usize) -> Option<bool> {
    let [flag, id] = read::<[u32; 2]>(screen.checked_add(8)?)?;
    if flag as u8 != 0 {
        return Some(true);
    }
    let expected = match id {
        0x0c727881 => 0x9d88e49e, // BuckMe
        0x590c3b27 => 0x09d28e26, // Snapmatic
        0x67158214 => 0xad42875b, // Real estate
        0x6eaf6b7d => 0xc6704f89, // News
        0x1a7e17bc => 0xc3de74ca, // Photos
        0xc703db5f => 0xb0dd96b0, // Rides
        _ => return Some(false),
    };
    if class(screen)? != expected {
        return None;
    }
    Some(read::<u8>(screen.checked_add(0x30)?)? != 0)
}

// Home stays registered and _enableInputs may stay true in another app.
// The home delegate points at the phone channel. Its list keeps inactive
// screens too. Only the active flag of a non-home screen blocks the grid.
// The phone channel outlives individual home instances. Registration is
// a discovery hint only. Reopening can replace the first screen without
// another matching registration. Never use the previous home as authority.
fn home() -> Option<usize> {
    match surface()? {
        Surface::Home(h) => Some(h),
        Surface::App => None,
    }
}

enum Surface {
    Home(usize),
    App,
}

// None means a transition or an inconsistent snapshot, never proof of launch.
fn surface() -> Option<Surface> {
    let hint = ROOT.load(Acquire);
    let channel = channel_of(hint).unwrap_or_else(|| PHONE_CHANNEL.load(Acquire));
    if class(channel) != Some(0x8b9612cb) || read::<u32>(channel + 12)? != CHANNEL {
        return None;
    }
    PHONE_CHANNEL.store(channel, Release);
    if read::<u8>(channel + 8)? != 1 {
        return None;
    }
    let list = read::<usize>(channel + 0x18)?;
    if class(list) != Some(0xceba3979) {
        return None;
    }
    let store = read::<usize>(list + 8)?;
    let meta = read::<[u32; 2]>(list + 16)?;
    let count = meta[0];
    let [len, room] = read::<[u32; 2]>(store.checked_add(8)?)?;
    if count == 0 || count > len || count > room || len > MAX as u32 {
        return None;
    }
    let root = read::<usize>(store + 40)?;
    if channel_of(root)? != channel {
        return None;
    }
    let h = root + 8;
    let mut active = read::<u32>(h + 8)? == 0x575e2a74;
    for i in 1..count {
        let screen = read::<usize>(store + 40 + i as usize * 8)?;
        if screen_active(screen)? {
            active = true;
            break;
        }
    }
    if read::<[u32; 2]>(list + 16)? != meta {
        return None;
    }
    if active {
        Some(Surface::App)
    } else if read::<u8>(h + 0x40)? == 1 {
        Some(Surface::Home(h))
    } else {
        None
    }
}

static REMIND_UNTIL: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
pub(super) fn reminders_button() -> u32 {
    let end = REMIND_UNTIL.load(Acquire);
    if end != 0
        && now() < end
        && larp_core::phone_context_active()
        && larp_core::phone_input_hijacked()
    {
        super::X
    } else {
        0
    }
}

pub(super) fn home_ready() -> bool {
    INBOX.load(Acquire) == 0 && home().is_some()
}
pub(super) fn observe(controls: bool) -> bool {
    let state = if INBOX.load(Acquire) != 0 {
        Some(Surface::App)
    } else if controls || LINK.get().is_some_and(|l| l.get() & 7 == LAUNCH) {
        surface()
    } else {
        None
    };
    let desktop = controls && matches!(state, Some(Surface::Home(_)));
    if let Some(l) = LINK.get() {
        advance_launch(l, desktop, matches!(state, Some(Surface::App)));
    }
    larp_core::set_phone_context(desktop);
    desktop
}

fn advance_launch(l: &Link, desktop: bool, active: bool) {
    if !desktop {
        REMIND_UNTIL.store(0, Release)
    }
    let v = l.get();
    if active && v & 7 == LAUNCH && fresh(v) && l.advance(v, OPEN) {
        tracing::info!("Vice Phone: native handoff {:08x}", app(v));
    }
    if desktop && v & 7 == OPEN && l.advance(v, DONE) {
        tracing::info!("Vice Phone: home resumed {:08x}", app(v));
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Tile {
    home: usize,
    list: usize,
    generation: u32,
    slot: u32,
    id: u32,
    label: u32,
    dot: bool,
}
fn grid(h: usize, offset: usize) -> Option<Vec<Tile>> {
    let list = read::<usize>(h + offset)?;
    let storage = read::<usize>(list.checked_add(8)?)?;
    let [count, generation] = read::<[u32; 2]>(list + 16)?;
    let [len, room] = read::<[u32; 2]>(storage.checked_add(8)?)?;
    if count == 0 || count > room || count > len || room > 128 || len > 128 {
        return None;
    }
    let mut rows = Vec::with_capacity(count as usize);
    for slot in 0..count {
        let wrapper = read::<usize>(storage + 0x28 + 8 * slot as usize)?;
        if class(wrapper) != Some(0x3300f2b0) {
            return None;
        }
        let item = read::<usize>(wrapper + 8)?;
        if class(item) != Some(0x5e564f80) {
            return None;
        }
        let [dot, enabled] = read::<[u8; 2]>(item + 24)?;
        if enabled != 1 {
            continue;
        }
        let [id, label] = read::<[u32; 2]>(item + 8)?;
        if id == 0 || id == REMINDERS || label == 0 {
            continue;
        }
        rows.push(Tile {
            home: h,
            list,
            generation,
            slot,
            id,
            label,
            dot: dot != 0,
        });
    }
    if read::<[u32; 2]>(list + 16)? != [count, generation] {
        return None;
    }
    Some(rows)
}
fn unique(rows: &[Tile], id: u32) -> Option<Tile> {
    let mut matches = rows.iter().filter(|t| t.id == id);
    let first = *matches.next()?;
    matches.next().is_none().then_some(first)
}
fn snapshot(h: usize) -> Option<Vec<Tile>> {
    grid(h, 0x28)
}
// Title 1.0.2.1: h is the UiHomeScreenApp payload (root + 8).
// +0x28 is the icon grid. +0x30 is _notificationsList. Never infer the
// second list from icon dots, nor read the contents of a reminder.
fn reminder_count(h: usize) -> Option<u32> {
    let list = read::<usize>(h.checked_add(0x30)?)?;
    if class(list)? != 0x847b8fc4 {
        return None;
    }
    let meta = read::<[u32; 2]>(list + 16)?;
    let count = meta[0];
    let storage = read::<usize>(list + 8)?;
    if count > 0 {
        if class(storage)? != 0xe4bf15e8 {
            return None;
        }
        let [length, capacity] = read::<[u32; 2]>(storage + 8)?;
        if count > length || length > capacity {
            return None;
        }
        let first = read::<usize>(storage + 40)?;
        if class(first)? != 0x3300f2b0 || class(read::<usize>(first + 8)?)? != 0x3233d6b0 {
            return None;
        }
    }
    (read::<[u32; 2]>(list + 16)? == meta
        && read::<usize>(list + 8)? == storage
        && read::<usize>(h + 0x30)? == list).then_some(count)
}

// Retail 1.0.2.1 only (install checks the title hash). The resolved timecycle
// buffer at +0xab48d40 stores climate_temperature at float index 0x470 in
// Celsius, before the phone converts it to the user's display units.
fn weather() -> Option<(u32, i8)> {
    let base = BASE.load(Acquire);
    if base == 0 { return None; }
    let m = larp_game::hooks::hooks(super::phone_context::BUILD)?.weather_rain.as_ref()?.manager;
    if read::<u32>(base + m.type_count)? != 168 { return None; }
    let table = read::<usize>(base + m.types)?;
    let [from, to, weight] = read::<[u32; 3]>(base + m.prev)?;
    let index = dominant_weather(from, to, f32::from_bits(weight))?;
    // Same type -> info -> icon lookup as the title's weather UI.
    let info = read::<usize>(table.checked_add(index * 0x38 + 0x30)?)?;
    let icon = read::<u32>(info.checked_add(0x20)?)?;
    let c = f32::from_bits(read::<u32>(base + 0xab48d40 + 0x470 * 4)?);
    (icon != 0 && (-80.0..=65.0).contains(&c) && read::<usize>(base + m.types)? == table)
        .then_some((icon, c.round() as i8))
}

fn dominant_weather(from: u32, to: u32, weight: f32) -> Option<usize> {
    if !(0.0..=1.0).contains(&weight) { return None; }
    let index = if weight >= 0.5 { to } else { from };
    (index < 168).then_some(index as usize)
}

#[test]
fn whatup_weather_transition() {
    assert_eq!(dominant_weather(66, 68, 0.1), Some(66));
    assert_eq!(dominant_weather(66, 68, 0.9), Some(68));
    assert_eq!(dominant_weather(66, 168, 1.0), None);
    assert_eq!(dominant_weather(66, 68, f32::NAN), None);
}

static REFRESH: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
fn publish_grid(l: &Link) {
    if !larp_core::phone_context_active() {
        return;
    }
    let time = now();
    let next = REFRESH.load(Relaxed);
    if time < next
        || REFRESH
            .compare_exchange(next, time + 300, AcqRel, Relaxed)
            .is_err()
    {
        return;
    }
    let current = home();
    l.publish_reminder_count(current.and_then(reminder_count), time);
    l.publish_weather(current.and_then(|_| weather()), time);
    if let Some(rows) = current.and_then(snapshot) {
        let ids: Vec<_> = rows
            .iter()
            .filter(|t| unique(&rows, t.id).is_some())
            .map(|t| t.id as u64 | ((t.dot as u64) << 32))
            .collect();
        l.publish(&ids);
    }
}

#[repr(C, align(16))]
struct Event {
    kind: u32,
    slot: u32,
    value: u32,
    pad: u32,
    extra: u64,
}
#[cfg(not(test))]
fn enqueue(kind: u32, slot: u32, value: u32) -> bool {
    let base = BASE.load(Acquire);
    if base == 0 {
        return false;
    }
    // SAFETY: both signatures were checked at startup. The title copies the
    // event synchronously; this runs on its own phone UI queue thread.
    unsafe {
        let queue: unsafe extern "C" fn() -> usize = std::mem::transmute(base + 0x44d1120);
        let push: unsafe extern "C" fn(usize, u32, *const Event) -> u8 =
            std::mem::transmute(base + 0x1b96760);
        let q = queue();
        q != 0
            && push(
                q,
                CHANNEL,
                &Event {
                    kind,
                    slot,
                    value,
                    pad: 0,
                    extra: 0,
                },
            ) != 0
    }
}

static TARGET: std::sync::Mutex<Option<(u64, Tile)>> = std::sync::Mutex::new(None);
unsafe extern "C" fn poll(regs: *mut Regs) {
    // SAFETY: callhook saves the channel argument in rcx.
    if unsafe { (*regs).rcx as u32 } != CHANNEL {
        return;
    }
    let Some(l) = LINK.get() else { return };
    let v = l.get();
    if !matches!(v & 7, REQUEST | FOCUS) {
        publish_grid(l);
        return;
    }
    let Ok(mut target) = TARGET.try_lock() else {
        return;
    };
    if l.get() != v {
        return;
    }
    let fail = |reason: &str| {
        if l.advance(v, FAILED) {
            tracing::warn!("Vice Phone: {reason}");
        }
    };
    if !fresh(v) || !larp_core::phone_input_hijacked() || !home_ready() {
        fail("phone not interactive");
        return;
    }
    let Some(h) = home() else {
        fail("home unavailable");
        return;
    };
    if app(v) == REMINDERS {
        // The sheet is the native home X action, not a grid tile.
        if v & 7 == REQUEST && l.advance(v, LAUNCH) {
            REMIND_UNTIL.store(now() + 130, Release);
            tracing::info!("Vice Phone: reminders requested");
        }
        return;
    }
    let Some(tile) = snapshot(h).and_then(|rows| unique(&rows, app(v))) else {
        fail("no unique unlocked native tile");
        return;
    };
    if v & 7 == REQUEST {
        *target = Some((v >> 3, tile));
        if l.advance(v, FOCUS) {
            if !enqueue(0x984750e7, tile.slot, tile.id) {
                tracing::warn!("WhatUp: focus refused");
                l.advance((v & !7) | FOCUS, FAILED);
                return;
            }
            tracing::info!("Vice Phone: focus {:08x} slot {}", tile.id, tile.slot);
        }
    } else {
        if *target != Some((v >> 3, tile)) {
            fail("grid changed");
            return;
        }
        if read::<u32>(h + 0x44) != Some(tile.label) {
            return;
        }
        if l.advance(v, LAUNCH) {
            if !enqueue(0xb841988c, 0, 0xe15de0a1) {
                tracing::warn!("WhatUp: launch refused");
                l.advance((v & !7) | LAUNCH, FAILED);
                return;
            }
            tracing::info!("Vice Phone: launch {:08x}", tile.id);
        }
    }
}

#[cfg(test)]
static LOG: std::sync::Mutex<Vec<(u32, u32, u32)>> = std::sync::Mutex::new(Vec::new());
#[cfg(test)]
fn enqueue(kind: u32, slot: u32, value: u32) -> bool {
    LOG.lock().unwrap().push((kind, slot, value));
    true
}
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn whatup_native_reminder_list_counts_only_valid_rows() {
        let list_class = [0u64, 0, 0, 0x847b8fc4];
        let store_class = [0u64, 0, 0, 0xe4bf15e8];
        let wrap_class = [0u64, 0, 0, 0x3300f2b0];
        let item_class = [0u64, 0, 0, 0x3233d6b0];
        let item = [item_class.as_ptr() as u64];
        let mut wrapper = [wrap_class.as_ptr() as u64, item.as_ptr() as u64];
        let w = wrapper.as_ptr() as u64;
        let store = [store_class.as_ptr() as u64, (2u64 << 32) | 2, 0, 0, 0, w, w];
        let mut list = [list_class.as_ptr() as u64, store.as_ptr() as u64, 0];
        let mut h = [0u64; 7];
        h[6] = list.as_ptr() as u64;
        let count = || reminder_count(std::hint::black_box(&h).as_ptr() as usize);
        for n in 0..=2 {
            list[2] = (3 << 32) | n;
            std::hint::black_box(&list);
            assert_eq!(count(), Some(n as u32));
        }
        list[2] = 3;
        std::hint::black_box(&list);
        assert_eq!(count(), None);
        list[2] = 1;
        wrapper[1] = 0;
        std::hint::black_box((&wrapper, &list));
        assert_eq!(count(), None);
        assert_eq!(reminder_count(0), None);
    }

    #[test]
    fn whatup_derived_screen_returns_to_cached_inactive_state() {
        let cls = [0u64, 0, 0, 0x9d88e49e];
        let mut page = [
            cls.as_ptr() as u64,
            0x0c72788100000000,
            0,
            0,
            0,
            0,
            0x100000001,
        ];
        let active = |p: &[u64]| screen_active(std::hint::black_box(p).as_ptr() as usize);
        assert_eq!(active(&page), Some(true));
        page[6] -= 1;
        assert_eq!(active(&page), Some(false));
        page[1] = 0x590c3b2700000000;
        assert_eq!(active(&page), None);
        page[1] = 0xdaaf495000000000;
        page[6] = 1;
        assert_eq!(active(&page), Some(false));
    }

    #[test]
    fn whatup_grid_locks_and_ambiguity() {
        let cls_item = [0u64, 0, 0, 0x5e564f80];
        let cls_wrapper = [0u64, 0, 0, 0x3300f2b0];
        let mut item = [cls_item.as_ptr() as u64, 0x0000000800000007, 1, 0x100];
        let wrapper = [cls_wrapper.as_ptr() as u64, item.as_ptr() as u64];
        let mut storage = [
            0u64,
            2u64 << 32 | 2,
            0,
            0,
            0,
            wrapper.as_ptr() as u64,
            wrapper.as_ptr() as u64,
        ];
        let mut list = [0u64, storage.as_ptr() as u64, 1];
        let h = [0u64, 0, 0, 0, 0, list.as_ptr() as u64];
        let lookup = || grid(h.as_ptr() as usize, 0x28).and_then(|r| unique(&r, 7));
        assert_eq!(lookup().unwrap().id, 7);
        item[3] = 0;
        std::hint::black_box(&item);
        assert_eq!(lookup(), None);
        item[3] = 0x100;
        list[2] = 2;
        std::hint::black_box((&list, &item));
        assert_eq!(lookup(), None);
        list[2] = 1;
        storage[5] = 0;
        std::hint::black_box((&list, &storage));
        assert_eq!(lookup(), None);
    }

    #[test]
    fn whatup_focus_once_launch_once_and_return_only_on_home() {
        let cls_home = [0u64, 0, 0, HOME as u64];
        let cls_sms = [0u64, 0, 0, SMS as u64];
        let sms = [cls_sms.as_ptr() as u64, 0];
        let cls_item = [0u64, 0, 0, 0x5e564f80];
        let cls_wrapper = [0u64, 0, 0, 0x3300f2b0];
        let item = [cls_item.as_ptr() as u64, 0x0000000800000007, 2, 0x100];
        let wrapper = [cls_wrapper.as_ptr() as u64, item.as_ptr() as u64];
        let storage = [0u64, 1u64 << 32 | 1, 0, 0, 0, wrapper.as_ptr() as u64];
        let list = [0u64, storage.as_ptr() as u64, 1];
        let mut h = [
            cls_home.as_ptr() as u64,
            0,
            0,
            0,
            0,
            0,
            list.as_ptr() as u64,
            0,
            0,
            1,
        ];
        let mut regs = Regs {
            rcx: CHANNEL as u64,
            ..unsafe { std::mem::zeroed() }
        };
        let pid = std::process::id() ^ 0x4000_0000;
        assert!(LINK.set(Link::map(pid, true).unwrap()).is_ok());
        let host = Link::map(pid, false).unwrap();
        ROOT.store(h.as_ptr() as usize, Release);
        let channel_cls = [0u64, 0, 0, 0x8b9612cb];
        let list_cls = [0u64, 0, 0, 0xceba3979];
        let mut other = [0u64, 0];
        let mut stack = [
            0u64,
            2u64 << 32 | 2,
            0,
            0,
            0,
            h.as_ptr() as u64,
            other.as_ptr() as u64,
        ];
        let screens = [list_cls.as_ptr() as u64, stack.as_ptr() as u64, 2];
        let channel = [
            channel_cls.as_ptr() as u64,
            (CHANNEL as u64) << 32 | 1,
            0,
            screens.as_ptr() as u64,
        ];
        let delegate = [0u64, 0, 0, 0, 0, channel.as_ptr() as u64];
        h[3] = delegate.as_ptr() as u64;
        let ctx = [0xeac5f72d];
        let desktop = |contexts: &[u32]| {
            super::super::phone_context::publish(contexts);
            larp_core::phone_context_active()
        };
        assert!(desktop(&ctx));
        other[1] = 1;
        std::hint::black_box(&other);
        assert!(!desktop(&ctx));
        other[1] = 0;
        std::hint::black_box(&other);
        h[2] = 0x575e2a74;
        std::hint::black_box(&h);
        assert!(!desktop(&ctx));
        h[2] = 0;
        // Native app outside the WhatUp handshake. Home may stay registered.
        h[9] = 0;
        std::hint::black_box(&h);
        assert!(!desktop(&ctx));
        h[9] = 1;
        std::hint::black_box(&h);
        assert!(desktop(&ctx));
        larp_core::set_phone_input(larp_core::PhoneInput::Desktop, 300);
        host.word().store(request(7), Release);
        unsafe {
            poll(&mut regs);
            poll(&mut regs);
        }
        assert_eq!(host.get() & 7, FOCUS);
        assert_eq!(LOG.lock().unwrap().len(), 1);
        h[9] = 8u64 << 32 | 1;
        std::hint::black_box(&h);
        unsafe {
            poll(&mut regs);
            poll(&mut regs);
        }
        assert_eq!(host.get() & 7, LAUNCH);
        assert_eq!(
            *LOG.lock().unwrap(),
            [(0x984750e7, 0, 7), (0xb841988c, 0, 0xe15de0a1)]
        );
        assert!(!desktop(&[]));
        assert_eq!(host.get() & 7, LAUNCH);
        assert!(!larp_core::phone_input_hijacked());
        assert!(desktop(&ctx));
        assert_eq!(host.get() & 7, LAUNCH);
        other[1] = 1;
        std::hint::black_box(&other);
        assert!(!desktop(&ctx));
        assert_eq!(host.get() & 7, OPEN);
        other[1] = 0;
        std::hint::black_box(&other);
        assert!(desktop(&ctx));
        assert_eq!(host.get() & 7, DONE);
        host.word().store((request(SMS_ID) & !7) | LAUNCH, Release);
        let arg = [0xface6fbeusize, sms.as_ptr() as usize];
        let cell = arg.as_ptr();
        regs.rcx = std::ptr::addr_of!(cell) as u64;
        unsafe {
            register(&mut regs);
        }
        assert!(!desktop(&ctx));
        assert_eq!(host.get() & 7, OPEN);
        assert!(!larp_core::phone_input_hijacked());
        assert!(!desktop(&ctx));
        let cell = &arg[1] as *const usize;
        regs.rcx = std::ptr::addr_of!(cell) as u64;
        unsafe {
            unregister(&mut regs);
        }
        assert!(!desktop(&[]));
        h[9] = 0;
        std::hint::black_box(&h);
        assert!(!desktop(&ctx));
        h[9] = 1;
        std::hint::black_box(&h);
        assert!(desktop(&ctx));
        assert_eq!(host.get() & 7, DONE);
        ROOT.store(0, Release);
        let mut reopened = h;
        reopened[9] = 1;
        stack[5] = reopened.as_ptr() as u64;
        std::hint::black_box((&stack, &reopened));
        assert!(desktop(&ctx));
        assert_eq!(home(), Some(reopened.as_ptr() as usize + 8));
        stack[5] = 0;
        std::hint::black_box(&stack);
        assert!(!desktop(&ctx));
        PHONE_CHANNEL.store(0, Release);
    }
}
