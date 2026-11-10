//! What Windows calls a key. CEF reads a key's native code as the
//! `lParam` of `WM_KEYDOWN`: a repeat count of 1, the set-1 scan code in
//! bits 16–23 and the extended-key flag in bit 24, from which Chromium takes
//! the DOM `code`. The editing keys carry the control character `WM_CHAR`
//! would (Backspace is BS); Delete and the arrows none.

pub fn native_code(windows: i32) -> i32 {
    let (scan, extended) = match windows {
        0x08 => (0x0E, false),
        0x09 => (0x0F, false),
        0x0D => (0x1C, false),
        0x10 => (0x2A, false),
        0x11 => (0x1D, false),
        0x12 => (0x38, false),
        0x1B => (0x01, false),
        0x20 => (0x39, false),
        0x21 => (0x49, true),
        0x22 => (0x51, true),
        0x23 => (0x4F, true),
        0x24 => (0x47, true),
        0x25 => (0x4B, true),
        0x26 => (0x48, true),
        0x27 => (0x4D, true),
        0x28 => (0x50, true),
        0x2E => (0x53, true),
        0x30 => (0x0B, false),
        0x31..=0x39 => (windows - 0x31 + 0x02, false),
        0x41..=0x5A => (LETTERS[(windows - 0x41) as usize], false),
        0x5B => (0x5B, true),
        0x5C => (0x5C, true),
        0x70..=0x79 => (windows - 0x70 + 0x3B, false),
        0x7A => (0x57, false),
        0x7B => (0x58, false),
        0xBA => (0x27, false),
        0xBB => (0x0D, false),
        0xBC => (0x33, false),
        0xBD => (0x0C, false),
        0xBE => (0x34, false),
        0xBF => (0x35, false),
        0xC0 => (0x29, false),
        0xDB => (0x1A, false),
        0xDC => (0x2B, false),
        0xDD => (0x1B, false),
        0xDE => (0x28, false),
        _ => return 0,
    };
    1 | (scan << 16) | (i32::from(extended) << 24)
}

pub fn function_char(windows: i32) -> Option<char> {
    match windows {
        0x08 | 0x09 | 0x0D | 0x1B => char::from_u32(windows as u32),
        _ => None,
    }
}

const LETTERS: [i32; 26] = [
    0x1E, 0x30, 0x2E, 0x20, 0x12, 0x21, 0x22, 0x23, 0x17, 0x24, 0x25, 0x26, 0x32, 0x31, 0x18, 0x19, 0x10, 0x13, 0x1F,
    0x14, 0x16, 0x2F, 0x11, 0x2D, 0x15, 0x2C,
];

#[cfg(test)]
mod tests {
    use super::*;

    fn scan(code: i32) -> (i32, bool) {
        ((code >> 16) & 0xFF, code & (1 << 24) != 0)
    }

    #[test]
    fn keys_carry_their_scan_code_as_the_lparam_would() {
        assert_eq!(native_code(0x41) & 0xFFFF, 1, "a repeat count of one");
        assert_eq!(scan(native_code(0x08)), (0x0E, false), "Backspace");
        assert_eq!(scan(native_code(0x0D)), (0x1C, false), "Enter");
        assert_eq!(scan(native_code(0x2E)), (0x53, true), "Delete is extended");
        assert_eq!(scan(native_code(0x25)), (0x4B, true), "Left is extended");
        assert_eq!(scan(native_code(0x41)), (0x1E, false), "A");
        assert_eq!(scan(native_code(0x5A)), (0x2C, false), "Z");
        assert_eq!(scan(native_code(0x30)), (0x0B, false), "0");
        assert_eq!(scan(native_code(0x31)), (0x02, false), "1");
        assert_eq!(scan(native_code(0x79)), (0x44, false), "F10");
        assert_eq!(scan(native_code(0x7B)), (0x58, false), "F12");
        assert_eq!(native_code(0xFF), 0, "unknown keys have none");
    }

    #[test]
    fn editing_keys_carry_the_character_wm_char_would() {
        assert_eq!(function_char(0x08), Some('\u{8}'), "Backspace");
        assert_eq!(function_char(0x0D), Some('\r'), "Enter");
        assert_eq!(function_char(0x2E), None, "Delete");
        assert_eq!(function_char(0x41), None, "letters type their own text");
    }
}
