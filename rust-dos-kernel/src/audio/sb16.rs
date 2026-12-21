#![allow(dead_code)]
use crate::arch::io::{outb, inb};
pub struct Sb16;
impl Sb16 {
    pub unsafe fn probe_and_init() -> bool {
        let base: u16 = 0x220;
        outb(base + 0x6, 1);
        for _ in 0..10000 { let _ = inb(base+0x6); }
        outb(base + 0x6, 0);
        for _ in 0..100000 {
            if (inb(base + 0x0E) & 0x80) != 0 {
                if inb(base + 0x0A) == 0xAA { return true; }
            }
        }
        false
    }
}
