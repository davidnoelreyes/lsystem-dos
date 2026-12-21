#![allow(dead_code)]
//! Capa unificada de entrada (PS/2 ahora; USB HID/BT HOGP futuro).
//! Todo en Rust, sin dependencias externas.
pub mod keymap;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KeyState { Pressed, Released }

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct UnifiedKeyEvent {
    pub scancode: u8,        // set 1 base (sin bit release)
    pub extended: bool,      // prefijo E0
    pub hid_usage: u16,      // Usage Page 0x07
    pub state: KeyState,
    pub ch: Option<u8>,      // ASCII (layout ES) si aplica
}

#[derive(Clone, Copy, Default)]
pub struct Modifiers {
    pub shift: bool,
    pub ctrl: bool,
    pub alt: bool,
    pub altgr: bool,
    pub caps: bool,
    pub numlock: bool,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Layout { Es, Us, La }
pub fn set_layout(l: Layout) {
    match l {
        Layout::Es => keymap::set_layout(keymap::KeyboardLayout::EsSpain),
        Layout::Us => keymap::set_layout(keymap::KeyboardLayout::UsQwerty),
        Layout::La => keymap::set_layout(keymap::KeyboardLayout::EsLatam),
    }
}
pub fn layout() -> Layout {
    match keymap::layout() {
        keymap::KeyboardLayout::EsSpain => Layout::Es,
        keymap::KeyboardLayout::UsQwerty => Layout::Us,
        keymap::KeyboardLayout::EsLatam => Layout::La,
    }
}

impl Modifiers {
    pub fn shifted(&self) -> bool { self.shift ^ self.caps }
}

pub fn scancode_to_hid_usage(sc: u8, extended: bool) -> u16 {
    if extended {
        return match sc {
            0x1C => 0x58, // keypad enter
            0x1D => 0xE4, // right ctrl
            0x35 => 0x54, // keypad /
            0x38 => 0xE6, // right alt (AltGr)
            0x47 => 0x4A, // home
            0x48 => 0x52, // up
            0x49 => 0x4B, // page up
            0x4B => 0x50, // left
            0x4D => 0x4F, // right
            0x4F => 0x4D, // end
            0x50 => 0x51, // down
            0x51 => 0x4E, // page down
            0x52 => 0x49, // insert
            0x53 => 0x4C, // delete
            0x5B => 0xE3, // left gui
            0x5C => 0xE7, // right gui
            0x5D => 0x65, // app
            _ => 0,
        };
    }
    match sc {
        0x01 => 0x29, // Esc
        0x02..=0x0A => 0x1E + (sc as u16 - 0x02), // 1-9
        0x0B => 0x27, // 0
        0x0C => 0x2D, // -
        0x0D => 0x2E, // =
        0x0E => 0x2A, // backspace
        0x0F => 0x2B, // tab
        0x10 => 0x14, 0x11 => 0x1A, 0x12 => 0x08, 0x13 => 0x15, 0x14 => 0x17,
        0x15 => 0x1C, 0x16 => 0x18, 0x17 => 0x0C, 0x18 => 0x12, 0x19 => 0x13,
        0x1A => 0x2F, 0x1B => 0x30,
        0x1C => 0x28, // enter
        0x1D => 0xE0, // left ctrl
        0x1E => 0x04, 0x1F => 0x16, 0x20 => 0x07, 0x21 => 0x09, 0x22 => 0x0A,
        0x23 => 0x0B, 0x24 => 0x0D, 0x25 => 0x0E, 0x26 => 0x0F, 0x27 => 0x33,
        0x28 => 0x34, 0x29 => 0x35,
        0x2A => 0xE1, // left shift
        0x2B => 0x31, // backslash
        0x2C => 0x1D, 0x2D => 0x1B, 0x2E => 0x06, 0x2F => 0x19, 0x30 => 0x05,
        0x31 => 0x11, 0x32 => 0x10, 0x33 => 0x36, 0x34 => 0x37, 0x35 => 0x38,
        0x36 => 0xE5, // right shift
        0x37 => 0x55, // keypad *
        0x38 => 0xE2, // left alt
        0x39 => 0x2C, // space
        0x3A => 0x39, // caps
        0x3B..=0x44 => 0x3A + (sc as u16 - 0x3B), // F1-F10
        0x45 => 0x53, // numlock
        0x46 => 0x47, // scroll lock
        0x47 => 0x5F, // kp7/home
        0x48 => 0x60, // kp8/up
        0x49 => 0x61, // kp9/pgup
        0x4A => 0x56, // kp-
        0x4B => 0x5C, // kp4/left
        0x4C => 0x5D, // kp5
        0x4D => 0x5E, // kp6/right
        0x4E => 0x57, // kp+
        0x4F => 0x59, // kp1/end
        0x50 => 0x5A, // kp2/down
        0x51 => 0x5B, // kp3/pgdn
        0x52 => 0x62, // kp0/ins
        0x53 => 0x63, // kp./del
        0x57 => 0x44, // F11
        0x58 => 0x45, // F12
        _ => 0,
    }
}

pub fn scancode_to_ascii_es(sc: u8, extended: bool, mods: &Modifiers) -> Option<u8> {
    let l = match keymap::layout() { keymap::KeyboardLayout::EsSpain|keymap::KeyboardLayout::EsLatam => Layout::Es, keymap::KeyboardLayout::UsQwerty => Layout::Us };
    scancode_to_ascii_layout(sc, extended, mods, l)
}

pub fn scancode_to_ascii_layout(sc: u8, extended: bool, mods: &Modifiers, layout: Layout) -> Option<u8> {
    if extended {
        // keypad enter
        if sc == 0x1C { return Some(b'\n'); }
        return None;
    }
    if sc == 0x39 { return Some(b' '); }
    if sc == 0x1C { return Some(b'\n'); }
    if sc == 0x0E { return Some(8); }
    if sc == 0x0F { return Some(b'\t'); }
    if sc == 0x56 { return Some(if mods.shift { b'>' } else { b'<' }); }

    // Numpad (cuando NumLock activo o siempre para números básicos)
    match sc {
        0x47 => return Some(b'7'),
        0x48 => return Some(b'8'),
        0x49 => return Some(b'9'),
        0x4B => return Some(b'4'),
        0x4C => return Some(b'5'),
        0x4D => return Some(b'6'),
        0x4F => return Some(b'1'),
        0x50 => return Some(b'2'),
        0x51 => return Some(b'3'),
        0x52 => return Some(b'0'),
        0x53 => return Some(b'.'),
        0x4A => return Some(b'-'),
        0x4E => return Some(b'+'),
        0x37 => return Some(b'*'),
        _ => {}
    }

    // AltGr combos comunes (ES)
    if mods.altgr {
        return match sc {
            0x03 => Some(b'@'), // 2
            0x04 => Some(b'#'), // 3
            0x05 => Some(b'~'), // 4
            0x07 => Some(b'&'), // 6
            0x1A => Some(b'['),
            0x1B => Some(b']'),
            0x28 => Some(b'{'),
            0x2B => Some(b'}'),
            0x56 => Some(b'\\'),
            _ => None,
        };
    }

    // Layouts (ASCII-safe)
    const NORMAL_ES: [u8; 58] = [
        0, 27, b'1',b'2',b'3',b'4',b'5',b'6',b'7',b'8',b'9',b'0',b'\'',b'!',8,
        b'\t',b'q',b'w',b'e',b'r',b't',b'y',b'u',b'i',b'o',b'p',b'`',b'+',b'\n',
        0, b'a',b's',b'd',b'f',b'g',b'h',b'j',b'k',b'l',b'n',b'\'',b'`',0,b'\\',
        b'z',b'x',b'c',b'v',b'b',b'n',b'm',b',',b'.',b'-',0,b'*',0,b' '
    ];
    const SHIFTED_ES: [u8; 58] = [
        0, 27, b'!',b'"',b'#',b'$',b'%',b'&',b'/',b'(',b')',b'=',b'?',b'?',8,
        b'\t',b'Q',b'W',b'E',b'R',b'T',b'Y',b'U',b'I',b'O',b'P',b'^',b'*',b'\n',
        0, b'A',b'S',b'D',b'F',b'G',b'H',b'J',b'K',b'L',b'N',b'"',b'^',0,b'|',
        b'Z',b'X',b'C',b'V',b'B',b'N',b'M',b';',b':',b'_',0,b'*',0,b' '
    ];
    const NORMAL_US: [u8; 58] = [
        0, 27, b'1',b'2',b'3',b'4',b'5',b'6',b'7',b'8',b'9',b'0',b'-',b'=',8,
        b'\t',b'q',b'w',b'e',b'r',b't',b'y',b'u',b'i',b'o',b'p',b'[',b']',b'\n',
        0, b'a',b's',b'd',b'f',b'g',b'h',b'j',b'k',b'l',b';',b'\'',b'`',0,b'\\',
        b'z',b'x',b'c',b'v',b'b',b'n',b'm',b',',b'.',b'/',0,b'*',0,b' '
    ];
    const SHIFTED_US: [u8; 58] = [
        0, 27, b'!',b'@',b'#',b'$',b'%',b'^',b'&',b'*',b'(',b')',b'_',b'+',8,
        b'\t',b'Q',b'W',b'E',b'R',b'T',b'Y',b'U',b'I',b'O',b'P',b'{',b'}',b'\n',
        0, b'A',b'S',b'D',b'F',b'G',b'H',b'J',b'K',b'L',b':',b'"',b'~',0,b'|',
        b'Z',b'X',b'C',b'V',b'B',b'N',b'M',b'<',b'>',b'?',0,b'*',0,b' '
    ];
    let (normal, shifted) = match layout { Layout::Es | Layout::La => (&NORMAL_ES, &SHIFTED_ES), Layout::Us => (&NORMAL_US, &SHIFTED_US) };
    if (sc as usize) < normal.len() {

        let base = normal[sc as usize];
        let mut c = if mods.shift { shifted[sc as usize] } else { base };
        if base >= b'a' && base <= b'z' {
            c = if mods.shifted() { base - 32 } else { base };
        }
        if c != 0 { return Some(c); }
    }
    None
}

pub fn decode_scancode(sc: u8, extended: bool, mods: &mut Modifiers) -> Option<UnifiedKeyEvent> {
    let released = sc & 0x80 != 0;
    let code = sc & 0x7F;
    let state = if released { KeyState::Released } else { KeyState::Pressed };

    // actualizar modificadores
    let pressed = !released;
    match (extended, code) {
        (false, 0x2A) | (false, 0x36) => { mods.shift = pressed; }
        (false, 0x1D) => { mods.ctrl = pressed; }
        (false, 0x38) => { mods.alt = pressed; }
        (true, 0x38) => { mods.altgr = pressed; }
        (true, 0x1D) => { mods.ctrl = pressed; }
        (false, 0x3A) if pressed => { mods.caps = !mods.caps; }
        (false, 0x45) if pressed => { mods.numlock = !mods.numlock; }
        _ => {}
    }

    let ch = scancode_to_ascii_es(code, extended, mods); // decodificar siempre; el caller decide
    Some(UnifiedKeyEvent {
        scancode: code,
        extended,
        hid_usage: scancode_to_hid_usage(code, extended),
        state,
        ch,
    })
}
