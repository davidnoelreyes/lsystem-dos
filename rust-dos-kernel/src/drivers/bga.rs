//! Bochs/QEMU VBE (BGA) - ports 0x01CE/0x01CF (driver bgad-inspired).
#![allow(dead_code)]
use crate::arch::io::{outw, inw};

pub const VBE_DISPI_IOPORT_INDEX: u16 = 0x01CE;
pub const VBE_DISPI_IOPORT_DATA:  u16 = 0x01CF;
pub const VBE_DISPI_INDEX_ID: u16 = 0x0;
pub const VBE_DISPI_INDEX_XRES: u16 = 0x1;
pub const VBE_DISPI_INDEX_YRES: u16 = 0x2;
pub const VBE_DISPI_INDEX_BPP:  u16 = 0x3;
pub const VBE_DISPI_INDEX_ENABLE: u16 = 0x4;
pub const VBE_DISPI_INDEX_BANK: u16 = 0x5;
pub const VBE_DISPI_INDEX_VIRT_WIDTH: u16 = 0x6;
pub const VBE_DISPI_INDEX_VIRT_HEIGHT: u16 = 0x7;
pub const VBE_DISPI_INDEX_X_OFFSET: u16 = 0x8;
pub const VBE_DISPI_INDEX_Y_OFFSET: u16 = 0x9;
pub const VBE_DISPI_DISABLED: u16 = 0x00;
pub const VBE_DISPI_ENABLED: u16 = 0x01;
pub const VBE_DISPI_LFB_ENABLED: u16 = 0x40;

pub fn bga_available() -> bool {
    let id = read_reg(VBE_DISPI_INDEX_ID);
    (0xB0C0..=0xB0C5).contains(&id)
}

pub fn read_reg(index: u16) -> u16 {
    unsafe { outw(VBE_DISPI_IOPORT_INDEX, index); inw(VBE_DISPI_IOPORT_DATA) }
}
pub fn write_reg(index: u16, value: u16) {
    unsafe { outw(VBE_DISPI_IOPORT_INDEX, index); outw(VBE_DISPI_IOPORT_DATA, value); }
}

pub fn set_mode(width: u16, height: u16, bpp: u16) -> bool {
    if !bga_available() { return false; }
    write_reg(VBE_DISPI_INDEX_ENABLE, VBE_DISPI_DISABLED);
    write_reg(VBE_DISPI_INDEX_XRES, width);
    write_reg(VBE_DISPI_INDEX_YRES, height);
    write_reg(VBE_DISPI_INDEX_BPP, bpp);
    write_reg(VBE_DISPI_INDEX_VIRT_WIDTH, width);
    write_reg(VBE_DISPI_INDEX_VIRT_HEIGHT, height);
    write_reg(VBE_DISPI_INDEX_X_OFFSET, 0);
    write_reg(VBE_DISPI_INDEX_Y_OFFSET, 0);
    write_reg(VBE_DISPI_INDEX_ENABLE, VBE_DISPI_ENABLED | VBE_DISPI_LFB_ENABLED);
    true
}

pub fn detect_and_log() {
    use crate::arch::serial::SerialPort; use core::fmt::Write;
    let mut s = SerialPort::com1();
    let id = read_reg(VBE_DISPI_INDEX_ID);
    if bga_available() {
        let _ = writeln!(s, "[OK] BGA/VBE: Bochs adapter detectado (id={:#06X})", id);
    } else {
        let _ = writeln!(s, "[INFO] BGA/VBE: no detectado (id={:#06X})", id);
    }
}
