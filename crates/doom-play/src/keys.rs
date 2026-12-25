//! What the keyboard and the mouse send, as the game wants it (`i_input.c`).
//! Keys count by their place on an American keyboard, whatever is printed on
//! them, as in the original.

use doom_core::input::{keys::*, Event};

// Places on the keyboard (`SDL_Scancode`) that are not in the table.
const SCANCODE_RETURN: u32 = 40;
const SCANCODE_KP_ENTER: u32 = 88;
const SCANCODE_LCTRL: u32 = 224;
const SCANCODE_LSHIFT: u32 = 225;
const SCANCODE_LALT: u32 = 226;
const SCANCODE_RCTRL: u32 = 228;
const SCANCODE_RSHIFT: u32 = 229;
const SCANCODE_RALT: u32 = 230;
/// `KMOD_LALT | KMOD_RALT`
const MOD_ALT: u16 = 0x100 | 0x200;

const PRTSCR: i32 = 0x80 + 0x59;
const HOME: i32 = 0x80 + 0x47;
const END: i32 = 0x80 + 0x4f;
const PGUP: i32 = 0x80 + 0x49;
const PGDN: i32 = 0x80 + 0x51;
const INS: i32 = 0x80 + 0x52;
const DEL: i32 = 0x80 + 0x53;
const KEYPAD_5: i32 = 0x80 + 0x4c;

/// `SCANCODE_TO_KEYS_ARRAY`, from number 40 on. Before that are the letters
/// and the digits.
#[rustfmt::skip]
const FROM_40: [i32; 64] = [
    ENTER, ESCAPE, BACKSPACE, TAB, b' ' as i32, b'-' as i32, b'=' as i32, b'[' as i32,
    b']' as i32, b'\\' as i32, 0, b';' as i32, b'\'' as i32, b'`' as i32, b',' as i32,
    b'.' as i32, b'/' as i32, CAPSLOCK, F1, F2, F3, F4, F5, F6, F7, F8, F9, F10, F11, F12,
    PRTSCR, SCRLCK, PAUSE, INS, HOME, PGUP, DEL, END, PGDN,
    RIGHTARROW, LEFTARROW, DOWNARROW, UPARROW,
    // The keypad.
    NUMLOCK, b'/' as i32, b'*' as i32, b'-' as i32, b'+' as i32, ENTER,
    END, DOWNARROW, PGDN, LEFTARROW, KEYPAD_5, RIGHTARROW, HOME, UPARROW, PGUP, INS,
    0, 0, 0, 0, b'=' as i32,
];

/// `TranslateKey`: the game's number of a key, if it has one.
pub fn translate(scancode: u32) -> Option<i32> {
    let code = match scancode {
        SCANCODE_LCTRL | SCANCODE_RCTRL => RCTRL,
        SCANCODE_LSHIFT | SCANCODE_RSHIFT => RSHIFT,
        SCANCODE_LALT | SCANCODE_RALT => RALT,
        4..=29 => i32::from(b'a') + scancode as i32 - 4,
        30..=38 => i32::from(b'1') + scancode as i32 - 30,
        39 => i32::from(b'0'),
        _ => *FROM_40.get(scancode.checked_sub(40)? as usize)?,
    };
    (code != 0).then_some(code)
}

/// Alt+Enter: `ToggleFullScreenKeyShortcut`
pub fn is_fullscreen_key(scancode: u32, modifiers: u16) -> bool {
    matches!(scancode, SCANCODE_RETURN | SCANCODE_KP_ENTER) && modifiers & MOD_ALT != 0
}

/// The buttons that are down: left, right, middle, wheel up, wheel down, and
/// two more.
#[derive(Debug, Default)]
pub struct Mouse {
    buttons: i32,
}

impl Mouse {
    fn event(&self) -> Event {
        Event::Mouse { buttons: self.buttons, dx: 0, dy: 0 }
    }

    /// `UpdateMouseButtonState`. `button` counts from 1: left, middle, right.
    pub fn button(&mut self, button: u8, down: bool) -> Option<Event> {
        let bit = match button {
            1 => 0,
            2 => 2,
            3 => 1,
            4..=8 => button + 1,
            _ => return None,
        };
        if down {
            self.buttons |= 1 << bit;
        } else {
            self.buttons &= !(1 << bit);
        }
        Some(self.event())
    }

    /// `MapMouseWheelToButtons`: a button that goes down and up.
    pub fn wheel(&mut self, y: i32) -> [Event; 2] {
        let bit = if y <= 0 { 4 } else { 3 };
        self.buttons |= 1 << bit;
        let down = self.event();
        self.buttons &= !(1 << bit);
        [down, self.event()]
    }

    /// `I_ReadMouse`: the way it went since the last frame.
    pub fn motion(&self, x: i32, y: i32) -> Option<Event> {
        let (dx, dy) = (accelerate(x), -accelerate(y));
        (x != 0 || y != 0).then_some(Event::Mouse { buttons: self.buttons, dx, dy })
    }
}

/// `AccelerateMouse`, with the original's settings: what is above 10 counts
/// twice.
fn accelerate(way: i32) -> i32 {
    way + way.signum() * (way.abs() - 10).max(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keys_have_the_numbers_of_the_original() {
        for (scancode, code) in [
            (4, b'a' as i32),
            (29, b'z' as i32),
            (30, b'1' as i32),
            (39, b'0' as i32),
            (40, ENTER),
            (44, b' ' as i32),
            (54, b',' as i32),
            (58, F1),
            (69, F12),
            (72, PAUSE),
            (79, RIGHTARROW),
            (82, UPARROW),
            (83, NUMLOCK),
            (88, ENTER),
            (90, DOWNARROW),
            (98, INS),
            (103, b'=' as i32),
            (224, RCTRL),
            (230, RALT),
        ] {
            assert_eq!(translate(scancode), Some(code), "{scancode}");
        }
        for scancode in [0, 3, 50, 99, 104, 227, 5000] {
            assert_eq!(translate(scancode), None, "{scancode}");
        }
    }

    #[test]
    fn the_mouse_has_its_buttons_in_another_order() {
        let mouse = |buttons, dx, dy| Event::Mouse { buttons, dx, dy };
        let mut m = Mouse::default();
        assert_eq!(m.button(3, true), Some(mouse(2, 0, 0)));
        assert_eq!(m.button(2, true), Some(mouse(6, 0, 0)));
        assert_eq!(m.wheel(1), [mouse(14, 0, 0), mouse(6, 0, 0)]);
        assert_eq!(m.wheel(-1), [mouse(22, 0, 0), mouse(6, 0, 0)]);
        assert_eq!(m.button(3, false), Some(mouse(4, 0, 0)));
        assert_eq!(m.button(9, true), None);
        // Up is forward, and fast ways are longer.
        assert_eq!(m.motion(10, -11), Some(mouse(4, 10, 12)));
        assert_eq!(m.motion(-15, 0), Some(mouse(4, -20, 0)));
        assert_eq!(m.motion(0, 0), None);
    }
}
