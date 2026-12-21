//! Realtek RTL8139 - driver mínimo real (RX/TX polling).
use crate::arch::io::{inb, inw, outb, outw, outl, inl};
use super::e1000::virt_to_phys;

pub const REG_IDR0: u16 = 0x00;
pub const REG_TSD0: u16 = 0x10;
pub const REG_TSAD0: u16 = 0x20;
pub const REG_RBSTART: u16 = 0x30;
pub const REG_CMD: u16 = 0x37;
pub const REG_CAPR: u16 = 0x38;
pub const REG_CBR: u16 = 0x3A;
pub const REG_IMR: u16 = 0x3C;
pub const REG_ISR: u16 = 0x3E;
pub const REG_RCR: u16 = 0x44;
pub const REG_CONFIG1: u16 = 0x52;

#[repr(align(256))]
struct RxBuf([u8; 8192 + 16 + 1500]);
static mut RX_BUF: RxBuf = RxBuf([0; 8192 + 16 + 1500]);
static mut TX_BUF: [u8; 2048] = [0; 2048];

pub struct Rtl8139 { pub io: u16, pub mac:[u8;6], pub rx_offset: u16, pub tx_cur: u8, pub ready:bool }
impl Rtl8139 {
    pub fn new(io:u16) -> Self { Self{io, mac:[0;6], rx_offset:0, tx_cur:0, ready:false} }
    pub unsafe fn init(&mut self) -> Result<(), &'static str> {
        outb(self.io+REG_CONFIG1, 0x00);
        outb(self.io+REG_CMD, 0x10); // reset
        for _ in 0..100000 { if inb(self.io+REG_CMD) & 0x10 == 0 { break; } core::hint::spin_loop(); }
        for i in 0..6 { self.mac[i]=inb(self.io+REG_IDR0+i as u16); }
        let rx_phys = virt_to_phys(core::ptr::addr_of!(RX_BUF.0) as u64) as u32;
        outl(self.io+REG_RBSTART, rx_phys);
        outw(self.io+REG_IMR, 0x0000);
        outw(self.io+REG_ISR, 0xFFFF);
        outl(self.io+REG_RCR, 0x0000_000F | (1<<7)); // AB+AM+APM+AAP + WRAP
        outb(self.io+REG_CMD, 0x0C); // RE+TE
        self.rx_offset = 0; self.tx_cur = 0; self.ready=true;
        Ok(())
    }
    pub unsafe fn send_frame(&mut self, frame:&[u8]) -> Result<(), &'static str> {
        if frame.is_empty() || frame.len()>TX_BUF.len() { return Err("rtl8139 frame"); }
        let cur = (self.tx_cur & 3) as u16;
        let n = frame.len();
        core::ptr::copy_nonoverlapping(frame.as_ptr(), core::ptr::addr_of_mut!(TX_BUF) as *mut u8, n);
        let phys = virt_to_phys(core::ptr::addr_of!(TX_BUF) as u64) as u32;
        outl(self.io + REG_TSAD0 + cur*4, phys);
        outl(self.io + REG_TSD0 + cur*4, n as u32); // clears OWN/start
        for _ in 0..1_000_000u32 {
            let st = inl(self.io + REG_TSD0 + cur*4);
            if (st & (1<<13)) != 0 { self.tx_cur = self.tx_cur.wrapping_add(1); return Ok(()); } // TOK
            core::hint::spin_loop();
        }
        Err("rtl8139 tx timeout")
    }
    pub unsafe fn poll_rx_frame(&mut self, out:&mut [u8]) -> Option<usize> {
        let cmd = inb(self.io + REG_CMD);
        if (cmd & 0x01) != 0 { return None; } // BUFE empty
        let base = core::ptr::addr_of!(RX_BUF.0) as *const u8;
        let off = self.rx_offset as usize;
        let status = core::ptr::read_unaligned(base.add(off) as *const u16);
        let len = core::ptr::read_unaligned(base.add(off+2) as *const u16) as usize;
        if status == 0 || len < 4 || len > 1600 { self.rx_offset = 0; outb(self.io + REG_CAPR, 0); return None; }
        let frame_len = len.saturating_sub(4);
        let copy_n = core::cmp::min(frame_len, out.len());
        for i in 0..copy_n { out[i] = *base.add((off + 4 + i) % (8192+16+1500)); }
        let new_off = ((off + len + 4 + 3) & !3) % 8192;
        self.rx_offset = new_off as u16;
        outw(self.io + REG_CAPR, self.rx_offset.wrapping_sub(16));
        Some(copy_n)
    }
}

