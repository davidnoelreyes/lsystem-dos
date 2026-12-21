//! RTC CMOS (puertos 0x70/0x71) - lectura de fecha/hora real.

use crate::arch::io::{inb, outb};

fn read_reg(reg: u8) -> u8 {
    unsafe {
        outb(0x70, reg);
        inb(0x71)
    }
}

fn bcd(v: u8) -> u8 { (v & 0x0F) + ((v / 16) * 10) }

pub struct RtcTime {
    pub second: u8,
    pub minute: u8,
    pub hour: u8,
    pub day: u8,
    pub month: u8,
    pub year: u16,
}

pub fn read() -> RtcTime {
    // Esperar a que no haya update-in-progress
    for _ in 0..100000 {
        if read_reg(0x0A) & 0x80 == 0 { break; }
    }
    let mut sec = read_reg(0x00);
    let mut min = read_reg(0x02);
    let mut hour = read_reg(0x04);
    let mut day = read_reg(0x07);
    let mut month = read_reg(0x08);
    let mut year = read_reg(0x09);
    let reg_b = read_reg(0x0B);
    let bcd_mode = reg_b & 0x04 == 0;
    let hour_24 = reg_b & 0x02 != 0;
    if bcd_mode {
        sec = bcd(sec); min = bcd(min); day = bcd(day); month = bcd(month); year = bcd(year);
        let pm = hour & 0x80 != 0;
        hour = bcd(hour & 0x7F);
        if !hour_24 && pm { hour = (hour + 12) % 24; }
    }
    RtcTime { second: sec, minute: min, hour, day, month, year: 2000 + year as u16 }
}
