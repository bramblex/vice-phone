use super::*;
use larp_core::PhoneInput;

/// Pad buttons exclusively masked while Vice Phone is active (LT/RT and analog sticks pass through).
pub(super) const PHONE_HIJACK_PAD_MASK: u32 =
    A | B | X | Y | UP | DOWN | LEFT | RIGHT | LEFT_SHOULDER | RIGHT_SHOULDER | RIGHT_STICK;

/// Keyboard virtual keys exclusively masked while Vice Phone is active (PC native-phone aligned).
pub(super) const fn is_phone_hijack_vk(vk: u8) -> bool {
    matches!(
        vk,
        0x26 /* Up */
            | 0x28 /* Down */
            | 0x25 /* Left */
            | 0x27 /* Right */
            | 0x0D /* Enter -> A */
            | 0x08 /* Backspace -> B */
            | b'R' /* Fn1 -> X */
            | b'F' /* Fn2 -> Y */
            | b'Q' /* LB */
            | b'E' /* RB */
            | b'C' /* R3 / Right Stick Click (Vice Phone toggle + hold force-exit) */
    )
}

pub(super) fn phone_pad_mask(mode: larp_core::PhoneInput) -> u32 {
    match mode {
        PhoneInput::Game => 0,
        PhoneInput::Hub => PHONE_HIJACK_PAD_MASK,
        PhoneInput::Desktop | PhoneInput::DesktopCancel => PHONE_HIJACK_PAD_MASK & !B,
    }
}


/// Sample once, before menus, native actions and keyboard-to-pad mapping.
/// A captured physical press cannot become a new game press on a handoff.
#[derive(Default)]
pub(super) struct PhoneFilter {
    toggle: TogglePress,
    captured: [u32; PADS + 1], // additional slot for native HID
    keys: [u64; 4],
}

#[derive(Default)]
struct TogglePress {
    held: bool,
    started: Option<(std::time::Instant, bool)>,
}

impl TogglePress {
    fn sample(&mut self, down: bool, enabled: bool, in_app: bool, now: std::time::Instant) -> bool {
        let was_down = std::mem::replace(&mut self.held, down);
        if !enabled {
            self.started = None;
        } else if down && !was_down {
            self.started = Some((now, in_app));
        } else if !down && was_down {
            if let Some((start, app)) = self.started.take() {
                // The host handles the long press to exit a running app.
                return !app || now.duration_since(start) < std::time::Duration::from_millis(550);
            }
        }
        false
    }
}

impl PhoneFilter {
    pub(super) fn sample_toggle(&mut self, pads: &[Option<PadState>; PADS], keys: &[KeyState], enabled: bool) {
        let link = whatup::mode_link();
        let down = pads.iter().flatten().any(|p| p.buttons & RIGHT_STICK != 0)
            || keys.iter().any(|k| k.virtual_key == b'C')
            // Middle mouse is the keyboard/mouse equivalent of R3 in Vice.
            || unsafe { windows_sys::Win32::UI::Input::KeyboardAndMouse::GetAsyncKeyState(4) < 0 };
        if self.toggle.sample(down, enabled && link.is_some(), link.is_some_and(|l| l.app_active()), std::time::Instant::now()) {
            if let Some(l) = link {
                l.select(l.selected() != Some(true));
                larp_core::set_phone_input(PhoneInput::Game, 0);
            }
        }
    }

    pub(super) fn sample(
        &mut self,
        pads: &mut [Option<PadState>; PADS],
        hid: Option<&mut PadState>,
        keys: &mut Vec<KeyState>,
        mode: PhoneInput,
        reserve_toggle: bool,
    ) {
        let mask = phone_pad_mask(mode) | if reserve_toggle { RIGHT_STICK } else { 0 };
        for (captured, pad) in self.captured.iter_mut()
            .zip(pads.iter_mut().map(Option::as_mut).chain([hid]))
        {
            if let Some(pad) = pad {
                *captured = (*captured | mask) & pad.buttons;
                pad.buttons &= !*captured;
            } else {
                *captured = 0;
            }
        }
        let mut held = [0u64; 4];
        keys.retain(|k| {
            let vk = k.virtual_key;
            let word = usize::from(vk / 64);
            let bit = 1u64 << (vk % 64);
            if self.keys[word] & bit != 0 || (reserve_toggle && vk == b'C')
                || (mode != PhoneInput::Game && is_phone_hijack_vk(vk))
            {
                held[word] |= bit;
                return false;
            }
            true
        });
        self.keys = held;
    }
}

#[cfg(test)]
mod ownership_tests {
    use super::*;

    #[test]
    fn phone_toggle_requires_a_local_press_and_preserves_app_hold() {
        let mut toggle = TogglePress::default();
        let t = std::time::Instant::now();
        let mut tick = |down, enabled, app, ms| toggle.sample(down, enabled, app, t + std::time::Duration::from_millis(ms));
        assert!(!tick(true, false, false, 0));
        assert!(!tick(false, true, false, 10));
        assert!(!tick(true, true, false, 20));
        assert!(tick(false, true, false, 50));
        assert!(!tick(true, true, true, 100));
        assert!(!tick(false, true, false, 700));
        assert!(!tick(true, true, true, 800));
        assert!(tick(false, true, true, 850));
        assert!(!tick(true, true, false, 900));
        assert!(!tick(true, false, false, 930));
        assert!(!tick(false, true, false, 950));
    }

    #[test]
    fn phone_hijack_holds_until_physical_release() {
        let mut filter = PhoneFilter::default();
        let mut sample = |mode, toggle, buttons, vk| {
            let pad = PadState { buttons, ..Default::default() };
            let mut pads = [None; PADS];
            pads[0] = Some(pad);
            let mut hid = pad;
            let mut keys = vec![KeyState { virtual_key: vk, ..Default::default() }];
            filter.sample(&mut pads, Some(&mut hid), &mut keys, mode, toggle);
            assert_eq!(pads[0].unwrap().buttons, hid.buttons);
            (hid.buttons, keys.len())
        };
        use PhoneInput::*;
        assert_eq!(sample(Game, true, RIGHT_STICK | A, b'C'), (A, 0));
        assert_eq!(sample(Hub, true, RIGHT_STICK | B | A | UP | MENU, 0x0d), (MENU, 0));
        assert_eq!(sample(Desktop, true, B | A | UP, 0x0d), (0, 0));
        assert_eq!(sample(Game, false, B | A | UP, 0x0d), (0, 0));
        assert_eq!(sample(Game, false, 0, b'W'), (0, 1));
        assert_eq!(sample(Desktop, true, B | A, b'W'), (B, 1));
        assert_eq!(sample(Game, false, RIGHT_STICK | A, 0x0d), (RIGHT_STICK, 1));
    }
}
