//! PC speaker (PIT canal 2 + puerto 0x61).

use crate::arch::io::{inb, outb};

pub fn beep(freq_hz: u32) {
    if freq_hz == 0 { return; }
    let div = (1193180u32 / freq_hz).max(1) as u16;
    unsafe {
        outb(0x43, 0xB6); // canal 2, lobyte/hibyte, mode 3
        outb(0x42, (div & 0xFF) as u8);
        outb(0x42, (div >> 8) as u8);
        let v = inb(0x61);
        if v & 3 != 3 { outb(0x61, v | 3); }
    }
}

pub fn off() {
    unsafe {
        let v = inb(0x61) & 0xFC;
        outb(0x61, v);
    }
}
