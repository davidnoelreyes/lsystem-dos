#![allow(dead_code)]
use crate::font::char_to_cp437;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum KeyboardLayout {
    EsSpain, // ES
    EsLatam, // LA
    UsQwerty,
}

#[derive(Default, Clone, Copy)]
pub struct Modifiers {
    pub lshift: bool,
    pub rshift: bool,
    pub lctrl: bool,
    pub rctrl: bool,
    pub lalt: bool,
    pub altgr: bool,
    pub caps_lock: bool,
    pub num_lock: bool,
}
impl Modifiers {
    #[inline] pub fn shift(&self) -> bool { self.lshift || self.rshift }
    #[inline] pub fn ctrl(&self) -> bool { self.lctrl || self.rctrl }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum DeadKey { None, Acute, Grave, Diaeresis, Circumflex, Tilde }

pub struct KeyboardEngine {
    pub layout: KeyboardLayout,
    pub mods: Modifiers,
    pub dead_key: DeadKey,
    pub extended_e0: bool,
    pub break_f0: bool, // Set 2 break prefix
    pub prefer_set2: bool,
}

impl KeyboardEngine {
    pub const fn new(layout: KeyboardLayout) -> Self {
        Self {
            layout,
            mods: Modifiers { lshift:false,rshift:false,lctrl:false,rctrl:false,lalt:false,altgr:false,caps_lock:false,num_lock:true },
            dead_key: DeadKey::None,
            extended_e0: false,
            break_f0: false,
            prefer_set2: false,
        }
    }

    fn map_set2_to_set1(code: u8) -> Option<u8> {
        Some(match code {
            0x1C => 0x1E, // A
            0x32 => 0x30, // B
            0x21 => 0x2E, // C
            0x23 => 0x20, // D
            0x24 => 0x12, // E
            0x2B => 0x21, // F
            0x34 => 0x22, // G
            0x33 => 0x23, // H
            0x43 => 0x17, // I
            0x3B => 0x24, // J
            0x42 => 0x25, // K
            0x4B => 0x26, // L
            0x3A => 0x32, // M
            0x31 => 0x31, // N
            0x44 => 0x18, // O
            0x4D => 0x19, // P
            0x15 => 0x10, // Q
            0x2D => 0x13, // R
            0x1B => 0x1F, // S
            0x2C => 0x14, // T
            0x3C => 0x16, // U
            0x2A => 0x2F, // V
            0x1D => 0x11, // W
            0x22 => 0x2D, // X
            0x35 => 0x15, // Y
            0x1A => 0x2C, // Z
            0x45 => 0x0B, // 0
            0x16 => 0x02, 0x1E => 0x03, 0x26 => 0x04, 0x25 => 0x05,
            0x2E => 0x06, 0x36 => 0x07, 0x3D => 0x08, 0x3E => 0x09, 0x46 => 0x0A,
            0x0E => 0x29, 0x4E => 0x0C, 0x55 => 0x0D,
            0x66 => 0x0E, 0x0D => 0x0F, 0x5A => 0x1C, 0x29 => 0x39,
            0x12 => 0x2A, 0x59 => 0x36, 0x14 => 0x1D, 0x11 => 0x38,
            0x58 => 0x3A, 0x76 => 0x01, 0x54 => 0x1A, 0x5B => 0x1B,
            0x4C => 0x27, 0x52 => 0x28, 0x5D => 0x2B, 0x61 => 0x56,
            0x41 => 0x33, 0x49 => 0x34, 0x4A => 0x35,
            0x7C => 0x37, 0x7B => 0x4A, 0x79 => 0x4E,
            0x77 => 0x45, 0x6C => 0x47, 0x75 => 0x48, 0x7D => 0x49,
            0x6B => 0x4B, 0x73 => 0x4C, 0x74 => 0x4D,
            0x69 => 0x4F, 0x72 => 0x50, 0x7A => 0x51,
            0x70 => 0x52, 0x71 => 0x53,
            _ => return None,
        })
    }

    fn apply_dead_key(&mut self, base: char) -> Option<char> {
        let dk = self.dead_key;
        self.dead_key = DeadKey::None;
        match (dk, base) {
            (DeadKey::Acute, 'a') => Some('á'), (DeadKey::Acute, 'e') => Some('é'),
            (DeadKey::Acute, 'i') => Some('í'), (DeadKey::Acute, 'o') => Some('ó'),
            (DeadKey::Acute, 'u') => Some('ú'), (DeadKey::Acute, 'A') => Some('Á'),
            (DeadKey::Acute, 'E') => Some('É'), (DeadKey::Acute, 'I') => Some('Í'),
            (DeadKey::Acute, 'O') => Some('Ó'), (DeadKey::Acute, 'U') => Some('Ú'),
            (DeadKey::Acute, ' ') => Some('\''),
            (DeadKey::Diaeresis, 'u') => Some('ü'), (DeadKey::Diaeresis, 'U') => Some('Ü'),
            (DeadKey::Diaeresis, 'a') => Some('ä'), (DeadKey::Diaeresis, 'e') => Some('ë'),
            (DeadKey::Diaeresis, 'i') => Some('ï'), (DeadKey::Diaeresis, 'o') => Some('ö'),
            (DeadKey::Diaeresis, 'A') => Some('Ä'), (DeadKey::Diaeresis, 'E') => Some('Ë'),
            (DeadKey::Diaeresis, 'I') => Some('Ï'), (DeadKey::Diaeresis, 'O') => Some('Ö'),
            (DeadKey::Diaeresis, ' ') => Some('"'),
            (DeadKey::Grave, 'a') => Some('à'), (DeadKey::Grave, 'e') => Some('è'),
            (DeadKey::Grave, 'i') => Some('ì'), (DeadKey::Grave, 'o') => Some('ò'),
            (DeadKey::Grave, 'u') => Some('ù'),
            (DeadKey::Grave, 'A') => Some('À'), (DeadKey::Grave, 'E') => Some('È'),
            (DeadKey::Grave, 'I') => Some('Ì'), (DeadKey::Grave, 'O') => Some('Ò'),
            (DeadKey::Grave, 'U') => Some('Ù'), (DeadKey::Grave, ' ') => Some('`'),
            (DeadKey::Circumflex, 'a') => Some('â'), (DeadKey::Circumflex, 'e') => Some('ê'),
            (DeadKey::Circumflex, 'i') => Some('î'), (DeadKey::Circumflex, 'o') => Some('ô'),
            (DeadKey::Circumflex, 'u') => Some('û'),
            (DeadKey::Circumflex, 'A') => Some('Â'), (DeadKey::Circumflex, 'E') => Some('Ê'),
            (DeadKey::Circumflex, 'I') => Some('Î'), (DeadKey::Circumflex, 'O') => Some('Ô'),
            (DeadKey::Circumflex, 'U') => Some('Û'), (DeadKey::Circumflex, ' ') => Some('^'),
            (DeadKey::Tilde, 'n') => Some('ñ'), (DeadKey::Tilde, 'N') => Some('Ñ'),
            (DeadKey::Tilde, 'a') => Some('ã'), (DeadKey::Tilde, 'o') => Some('õ'),
            (DeadKey::Tilde, 'A') => Some('Ã'), (DeadKey::Tilde, 'O') => Some('Õ'),
            (DeadKey::Tilde, ' ') => Some('~'),
            _ => Some(base), // dead key consumed but no composition
        }
    }

    /// Feed PS/2 scancode. Soporta Set 1 y Set 2 (auto-detecta 0xF0/E0 en Set2).
    pub fn feed_ps2_set1(&mut self, sc: u8) -> Option<char> {
        if sc == 0xE0 { self.extended_e0 = true; return None; }
        if sc == 0xE1 { return None; }
        if sc == 0xF0 { self.break_f0 = true; self.prefer_set2 = true; return None; }

        // Si vimos 0xF0, es claramente Set 2.
        if self.break_f0 {
            let code2 = sc;
            let released = true;
            let ext = self.extended_e0;
            self.break_f0 = false;
            self.extended_e0 = false;
            if let Some(code) = Self::map_set2_to_set1(code2) {
                return self.handle_make_break(ext, code, released);
            }
            return None;
        }

        // Heurística: ciertos bytes altos sin bit break típico Set1 pueden ser Set2 make.
        let looks_set2 = matches!(sc, 0x1C|0x32|0x21|0x23|0x24|0x2B|0x34|0x33|0x43|0x3B|0x42|0x4B|0x3A|0x31|0x44|0x4D|0x15|0x2D|0x1B|0x2C|0x3C|0x1D|0x22|0x35|0x1A|0x45|0x16|0x1E|0x26|0x25|0x2E|0x36|0x3D|0x3E|0x46|0x0E|0x4E|0x55|0x66|0x0D|0x5A|0x29|0x12|0x59|0x14|0x11|0x58|0x76|0x54|0x5B|0x4C|0x52|0x5D|0x61|0x41|0x49|0x4A|0x7C|0x7B|0x79|0x77|0x6C|0x75|0x7D|0x6B|0x73|0x74|0x69|0x72|0x7A|0x70|0x71);
        if self.prefer_set2 || (self.extended_e0 && looks_set2) {
            let ext = self.extended_e0;
            self.extended_e0 = false;
            if let Some(code) = Self::map_set2_to_set1(sc) {
                self.prefer_set2 = true;
                return self.handle_make_break(ext, code, false);
            }
        }

        let released = (sc & 0x80) != 0;
        let code = sc & 0x7F;
        let ext = self.extended_e0;
        self.extended_e0 = false;
        self.handle_make_break(ext, code, released)
    }

    fn handle_make_break(&mut self, ext: bool, code: u8, released: bool) -> Option<char> {
        match (ext, code) {
            (false, 0x2A) => { self.mods.lshift = !released; return None; }
            (false, 0x36) => { self.mods.rshift = !released; return None; }
            (false, 0x1D) => { self.mods.lctrl = !released; return None; }
            (true,  0x1D) => { self.mods.rctrl = !released; return None; }
            (false, 0x38) => { self.mods.lalt = !released; return None; }
            (true,  0x38) => { self.mods.altgr = !released; return None; }
            (false, 0x3A) if !released => { self.mods.caps_lock = !self.mods.caps_lock; return None; }
            (false, 0x45) if !released => { self.mods.num_lock = !self.mods.num_lock; return None; }
            _ => {}
        }
        if released { return None; }
        self.translate_scancode(ext, code)
    }

    /// Feed USB HID usage (page 0x07). pressed=true on make.
    pub fn feed_hid_usage(&mut self, usage: u16, pressed: bool) -> Option<char> {
        // Modifiers
        match usage {
            0xE1 => { self.mods.lshift = pressed; return None; }
            0xE5 => { self.mods.rshift = pressed; return None; }
            0xE0 => { self.mods.lctrl = pressed; return None; }
            0xE4 => { self.mods.rctrl = pressed; return None; }
            0xE2 => { self.mods.lalt = pressed; return None; }
            0xE6 => { self.mods.altgr = pressed; return None; }
            0x39 if pressed => { self.mods.caps_lock = !self.mods.caps_lock; return None; }
            0x53 if pressed => { self.mods.num_lock = !self.mods.num_lock; return None; }
            _ => {}
        }
        if !pressed { return None; }
        // Map common HID usages to Set1-like scancode codes for reuse
        let (ext, code) = hid_usage_to_set1(usage)?;
        self.translate_scancode(ext, code)
    }

    fn translate_scancode(&mut self, ext: bool, code: u8) -> Option<char> {
        let shift = self.mods.shift();
        let altgr = self.mods.altgr;
        let upper = shift ^ self.mods.caps_lock;

        if ext {
            return match code {
                0x1C => Some('\n'), // keypad enter
                0x35 => Some('/'),
                0x47 => None, 0x4F => None, 0x49 => None, 0x51 => None, // Home/End/PgUp/PgDn (special)
                0x52 => None, 0x53 => None, // Ins/Del
                0x48 => None, 0x50 => None, 0x4B => None, 0x4D => None, // arrows
                _ => None,
            };
        }

        match code {
            0x01 => return Some('\x1B'),
            0x0E => return Some('\x08'),
            0x0F => return Some('\t'),
            0x1C => return Some('\n'),
            0x39 => return Some(' '),
            0x37 => return Some('*'),
            0x4A => return Some('-'),
            0x4E => return Some('+'),
            0x47 if self.mods.num_lock => return Some('7'),
            0x48 if self.mods.num_lock => return Some('8'),
            0x49 if self.mods.num_lock => return Some('9'),
            0x4B if self.mods.num_lock => return Some('4'),
            0x4C if self.mods.num_lock => return Some('5'),
            0x4D if self.mods.num_lock => return Some('6'),
            0x4F if self.mods.num_lock => return Some('1'),
            0x50 if self.mods.num_lock => return Some('2'),
            0x51 if self.mods.num_lock => return Some('3'),
            0x52 if self.mods.num_lock => return Some('0'),
            0x53 if self.mods.num_lock => return Some('.'),
            _ => {}
        }

        let ch = match self.layout {
            KeyboardLayout::EsSpain | KeyboardLayout::EsLatam => self.map_es(code, shift, upper, altgr),
            KeyboardLayout::UsQwerty => self.map_us(code, shift, upper),
        }?;

        if self.dead_key != DeadKey::None {
            return self.apply_dead_key(ch);
        }
        Some(ch)
    }

    fn map_us(&mut self, code: u8, shift: bool, upper: bool) -> Option<char> {
        Some(match code {
            0x29 => if shift { '~' } else { '`' },
            0x02 => if shift { '!' } else { '1' },
            0x03 => if shift { '@' } else { '2' },
            0x04 => if shift { '#' } else { '3' },
            0x05 => if shift { '$' } else { '4' },
            0x06 => if shift { '%' } else { '5' },
            0x07 => if shift { '^' } else { '6' },
            0x08 => if shift { '&' } else { '7' },
            0x09 => if shift { '*' } else { '8' },
            0x0A => if shift { '(' } else { '9' },
            0x0B => if shift { ')' } else { '0' },
            0x0C => if shift { '_' } else { '-' },
            0x0D => if shift { '+' } else { '=' },
            0x10 => if upper { 'Q' } else { 'q' }, 0x11 => if upper { 'W' } else { 'w' },
            0x12 => if upper { 'E' } else { 'e' }, 0x13 => if upper { 'R' } else { 'r' },
            0x14 => if upper { 'T' } else { 't' }, 0x15 => if upper { 'Y' } else { 'y' },
            0x16 => if upper { 'U' } else { 'u' }, 0x17 => if upper { 'I' } else { 'i' },
            0x18 => if upper { 'O' } else { 'o' }, 0x19 => if upper { 'P' } else { 'p' },
            0x1A => if shift { '{' } else { '[' },
            0x1B => if shift { '}' } else { ']' },
            0x1E => if upper { 'A' } else { 'a' }, 0x1F => if upper { 'S' } else { 's' },
            0x20 => if upper { 'D' } else { 'd' }, 0x21 => if upper { 'F' } else { 'f' },
            0x22 => if upper { 'G' } else { 'g' }, 0x23 => if upper { 'H' } else { 'h' },
            0x24 => if upper { 'J' } else { 'j' }, 0x25 => if upper { 'K' } else { 'k' },
            0x26 => if upper { 'L' } else { 'l' },
            0x27 => if shift { ':' } else { ';' },
            0x28 => if shift { '"' } else { '\'' },
            0x2B => if shift { '|' } else { '\\' },
            0x56 => if shift { '|' } else { '\\' },
            0x2C => if upper { 'Z' } else { 'z' }, 0x2D => if upper { 'X' } else { 'x' },
            0x2E => if upper { 'C' } else { 'c' }, 0x2F => if upper { 'V' } else { 'v' },
            0x30 => if upper { 'B' } else { 'b' }, 0x31 => if upper { 'N' } else { 'n' },
            0x32 => if upper { 'M' } else { 'm' },
            0x33 => if shift { '<' } else { ',' },
            0x34 => if shift { '>' } else { '.' },
            0x35 => if shift { '?' } else { '/' },
            _ => return None,
        })
    }

    fn map_es(&mut self, code: u8, shift: bool, upper: bool, altgr: bool) -> Option<char> {
        Some(match code {
            0x29 => if self.layout == KeyboardLayout::EsSpain { if altgr { '\\' } else if shift { 'ª' } else { 'º' } } else { if shift { '°' } else { '|' } },
            0x02 => if altgr && self.layout == KeyboardLayout::EsSpain { '|' } else if shift { '!' } else { '1' },
            0x03 => if altgr && self.layout == KeyboardLayout::EsSpain { '@' } else if shift { '"' } else { '2' },
            0x04 => if altgr && self.layout == KeyboardLayout::EsSpain { '#' } else if shift { '·' } else { '3' },
            0x05 => if altgr { '~' } else if shift { '$' } else { '4' },
            0x06 => if altgr && self.layout == KeyboardLayout::EsSpain { '¬' } else if shift { '%' } else { '5' },
            0x07 => if altgr { '¬' } else if shift { '&' } else { '6' },
            0x08 => if shift { '/' } else { '7' },
            0x09 => if shift { '(' } else { '8' },
            0x0A => if shift { ')' } else { '9' },
            0x0B => if shift { '=' } else { '0' },
            0x0C => if altgr && self.layout == KeyboardLayout::EsLatam { '\\' } else if shift { '?' } else { '\'' },
            0x0D => if shift { '¿' } else { '¡' },
            0x10 => if altgr && self.layout == KeyboardLayout::EsLatam { '@' } else if upper { 'Q' } else { 'q' },
            0x11 => if upper { 'W' } else { 'w' },
            0x12 => if altgr { '€' } else if upper { 'E' } else { 'e' },
            0x13 => if upper { 'R' } else { 'r' },
            0x14 => if upper { 'T' } else { 't' },
            0x15 => if upper { 'Y' } else { 'y' },
            0x16 => if upper { 'U' } else { 'u' },
            0x17 => if upper { 'I' } else { 'i' },
            0x18 => if upper { 'O' } else { 'o' },
            0x19 => if upper { 'P' } else { 'p' },
            0x1A => {
                if altgr { '[' }
                else if shift {
                    self.dead_key = if self.layout == KeyboardLayout::EsSpain { DeadKey::Circumflex } else { DeadKey::Diaeresis };
                    return None;
                } else {
                    self.dead_key = if self.layout == KeyboardLayout::EsSpain { DeadKey::Grave } else { DeadKey::Acute };
                    return None;
                }
            }
            0x1B => if altgr { ']' } else if shift { '*' } else { '+' },
            0x1E => if upper { 'A' } else { 'a' },
            0x1F => if upper { 'S' } else { 's' },
            0x20 => if upper { 'D' } else { 'd' },
            0x21 => if upper { 'F' } else { 'f' },
            0x22 => if upper { 'G' } else { 'g' },
            0x23 => if upper { 'H' } else { 'h' },
            0x24 => if upper { 'J' } else { 'j' },
            0x25 => if upper { 'K' } else { 'k' },
            0x26 => if upper { 'L' } else { 'l' },
            0x27 => if upper { 'Ñ' } else { 'ñ' },
            0x28 => {
                if altgr { '{' }
                else if shift {
                    self.dead_key = if self.layout == KeyboardLayout::EsSpain { DeadKey::Diaeresis } else { DeadKey::Circumflex };
                    return None;
                } else {
                    self.dead_key = if self.layout == KeyboardLayout::EsSpain { DeadKey::Acute } else { DeadKey::Grave };
                    return None;
                }
            }
            0x2B => if altgr { '}' } else if shift { 'Ç' } else { 'ç' },
            0x56 => if altgr { '|' } else if shift { '>' } else { '<' },
            0x2C => if upper { 'Z' } else { 'z' },
            0x2D => if upper { 'X' } else { 'x' },
            0x2E => if upper { 'C' } else { 'c' },
            0x2F => if upper { 'V' } else { 'v' },
            0x30 => if upper { 'B' } else { 'b' },
            0x31 => if upper { 'N' } else { 'n' },
            0x32 => if upper { 'M' } else { 'm' },
            0x33 => if shift { ';' } else { ',' },
            0x34 => if shift { ':' } else { '.' },
            0x35 => if shift { '_' } else { '-' },
            _ => return None,
        })
    }
}

pub fn hid_usage_to_set1(usage: u16) -> Option<(bool, u8)> {
    let code = match usage {
        0x04 => 0x1E, 0x05 => 0x30, 0x06 => 0x2E, 0x07 => 0x20,
        0x08 => 0x12, 0x09 => 0x21, 0x0A => 0x22, 0x0B => 0x23,
        0x0C => 0x17, 0x0D => 0x24, 0x0E => 0x25, 0x0F => 0x26,
        0x10 => 0x32, 0x11 => 0x31, 0x12 => 0x18, 0x13 => 0x19,
        0x14 => 0x10, 0x15 => 0x13, 0x16 => 0x1F, 0x17 => 0x14,
        0x18 => 0x16, 0x19 => 0x2F, 0x1A => 0x11, 0x1B => 0x2D,
        0x1C => 0x15, 0x1D => 0x2C,
        0x1E => 0x02, 0x1F => 0x03, 0x20 => 0x04, 0x21 => 0x05,
        0x22 => 0x06, 0x23 => 0x07, 0x24 => 0x08, 0x25 => 0x09,
        0x26 => 0x0A, 0x27 => 0x0B,
        0x28 => 0x1C, 0x29 => 0x01, 0x2A => 0x0E, 0x2B => 0x0F, 0x2C => 0x39,
        0x2D => 0x0C, 0x2E => 0x0D, 0x2F => 0x1A, 0x30 => 0x1B,
        0x31 => 0x2B, 0x33 => 0x27, 0x34 => 0x28, 0x35 => 0x29,
        0x36 => 0x33, 0x37 => 0x34, 0x38 => 0x35,
        0x4F => return Some((true, 0x4D)), 0x50 => return Some((true, 0x4B)),
        0x51 => return Some((true, 0x50)), 0x52 => return Some((true, 0x48)),
        _ => return None,
    };
    Some((false, code))
}

static mut ENGINE: KeyboardEngine = KeyboardEngine::new(KeyboardLayout::EsSpain);

pub fn engine() -> &'static mut KeyboardEngine { unsafe { &mut *core::ptr::addr_of_mut!(ENGINE) } }
pub fn set_layout(l: KeyboardLayout) { engine().layout = l; }
pub fn layout() -> KeyboardLayout { engine().layout }
pub fn layout_name() -> &'static str { match layout() { KeyboardLayout::EsSpain=>"ES", KeyboardLayout::EsLatam=>"LA", KeyboardLayout::UsQwerty=>"US" } }
pub fn char_to_cp437_byte(c: char) -> u8 { char_to_cp437(c) }

/// Tabla CP437 (0x80..0xFF) en Unicode, para interpretar la pantalla de texto DOS.
const CP437_HIGH: &str = "ÇüéâäàåçêëèïîìÄÅÉæÆôöòûùÿÖÜ¢£¥₧ƒáíóúñÑªº¿⌐¬½¼¡«»░▒▓│┤╡╢╖╕╣║╗╝╜╛┐└┴┬├─┼╞╟╚╔╩╦╠═╬╧╨╤╥╙╘╒╓╫╪┘┌█▄▌▐▀αßΓπΣσµτΦΘΩδ∞φε∩≡±≥≤⌠⌡÷≈°∙·√ⁿ²■";
pub fn cp437_to_char(b: u8) -> char {
    if b < 0x80 { return b as char; }
    CP437_HIGH.chars().nth((b - 0x80) as usize).unwrap_or('?')
}

static mut CHAR_Q: [u8; 256] = [0; 256];
static mut CHAR_H: usize = 0;
static mut CHAR_T: usize = 0;
pub fn push_char(c: char) {
    let b = char_to_cp437_byte(c);
    if b == 0 { return; }
    unsafe { let next=(CHAR_H+1)%256; if next!=CHAR_T { CHAR_Q[CHAR_H]=b; CHAR_H=next; } }
}
pub fn pop_char() -> Option<u8> {
    unsafe { if CHAR_H==CHAR_T { None } else { let b=CHAR_Q[CHAR_T]; CHAR_T=(CHAR_T+1)%256; Some(b) } }
}
