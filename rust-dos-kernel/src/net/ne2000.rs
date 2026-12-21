//! NE2000 (ISA/PCI RTL8029AS) - definiciones reales.
pub const REG_CMD: u16 = 0x00;
pub const REG_PSTART: u16 = 0x01;
pub const REG_PSTOP: u16 = 0x02;
pub const REG_BOUNDARY: u16 = 0x03;
pub const REG_ISR: u16 = 0x07;
pub const REG_IMR: u16 = 0x0F;
pub const REG_DATA: u16 = 0x10;
pub const REG_RESET: u16 = 0x1F;

pub struct Ne2000 { pub io:u16, pub mac:[u8;6], pub ready:bool }
impl Ne2000 {
    pub fn new(io:u16) -> Self { Self{io, mac:[0;6], ready:false} }
    pub unsafe fn reset(&mut self) {
        use crate::arch::io::{inb,outb};
        let v = inb(self.io + REG_RESET);
        outb(self.io + REG_RESET, v);
        for _ in 0..100000 { core::hint::spin_loop(); }
    }
}
