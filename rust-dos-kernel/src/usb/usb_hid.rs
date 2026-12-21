//! USB HID Boot Protocol (teclado/ratón) - parser mínimo.
use crate::drivers::ps2;
use crate::input::keymap;

static mut LAST_KEYS: [u8; 6] = [0; 6];
static mut LAST_MODS: u8 = 0;

pub fn handle_keyboard_report(rep:&[u8]) {
    if rep.len() < 8 { return; }
    let mods = rep[0];
    let changed = mods ^ unsafe { LAST_MODS };
    // modifier bits: 0 LCtrl 1 LShift 2 LAlt 3 LGui 4 RCtrl 5 RShift 6 RAlt 7 RGui
    let map = [(0,0xE0u16),(1,0xE1),(2,0xE2),(4,0xE4),(5,0xE5),(6,0xE6)];
    for (bit, usage) in map {
        if changed & (1<<bit) != 0 {
            let pressed = mods & (1<<bit) != 0;
            let _ = keymap::engine().feed_hid_usage(usage, pressed);
        }
    }
    unsafe { LAST_MODS = mods; }

    // releases
    let prev = unsafe { LAST_KEYS };
    for &pk in &prev {
        if pk == 0 { continue; }
        if !rep[2..8].contains(&pk) {
            let _ = keymap::engine().feed_hid_usage(pk as u16, false);
        }
    }
    // presses
    for &kc in &rep[2..8] {
        if kc == 0 { continue; }
        if !prev.contains(&kc) {
            if let Some(ch) = keymap::engine().feed_hid_usage(kc as u16, true) {
                keymap::push_char(ch);
            } else {
                // fallback for enter/backspace/tab/space if engine didn't return via mapping
                match kc {
                    0x28 => keymap::push_char('\n'),
                    0x2A => keymap::push_char('\x08'),
                    0x2B => keymap::push_char('\t'),
                    0x2C => keymap::push_char(' '),
                    _ => {}
                }
            }
        }
    }
    unsafe { LAST_KEYS.copy_from_slice(&rep[2..8]); }
}

pub fn handle_mouse_report(rep:&[u8]) {
    if rep.len() < 3 { return; }
    let buttons = rep[0] & 0x07;
    let dx = rep[1] as i8 as i32;
    let dy = rep[2] as i8 as i32;
    ps2::inject_mouse(dx, dy, buttons);
}
