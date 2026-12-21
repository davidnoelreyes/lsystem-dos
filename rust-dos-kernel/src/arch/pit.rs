//! PIT 8253/8254 - canal 0 a ~100 Hz para ticks del sistema.

use super::io::outb;
use core::sync::atomic::{AtomicU64, Ordering};

static TICKS: AtomicU64 = AtomicU64::new(0);
const PIT_HZ: u32 = 1193182;
pub const TARGET_HZ: u32 = 100;

pub fn init() {
    let divisor = (PIT_HZ / TARGET_HZ) as u16;
    unsafe {
        outb(0x43, 0x36); // canal 0, lobyte/hibyte, modo 3
        outb(0x40, (divisor & 0xFF) as u8);
        outb(0x40, (divisor >> 8) as u8);
    }
}

pub fn tick() {
    TICKS.fetch_add(1, Ordering::Relaxed);
}

pub fn ticks() -> u64 {
    TICKS.load(Ordering::Relaxed)
}

pub fn seconds() -> u64 {
    ticks() / TARGET_HZ as u64
}
