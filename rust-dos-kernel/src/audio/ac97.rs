#![allow(dead_code)]
use crate::arch::io::{outl, inl, outw, outb};

#[repr(align(4096))] struct A<T>(T);
static mut BDL: A<[[u32;2];32]> = A([[0;2];32]);
static mut PCM_BUF: A<[[u16;256];32]> = A([[0;256];32]);

pub struct Ac97;
impl Ac97 {
    pub unsafe fn probe_and_init() -> bool {
        for bus in 0u8..=32 { for dev in 0u8..32 { for func in 0u8..8 {
            let addr = (1u32<<31)|((bus as u32)<<16)|((dev as u32)<<11)|((func as u32)<<8);
            outl(0xCF8, addr); let id = inl(0xCFC);
            let vendor = (id & 0xFFFF) as u16; if vendor==0xFFFF { continue; }
            outl(0xCF8, addr | 0x08); let classr = inl(0xCFC);
            let class=((classr>>24)&0xFF) as u8; let sub=((classr>>16)&0xFF) as u8;
            if class==0x04 && sub==0x01 {
                outl(0xCF8, addr | 0x10); let bar0 = inl(0xCFC) & 0xFFFF_FFFC;
                outl(0xCF8, addr | 0x14); let bar1 = inl(0xCFC) & 0xFFFF_FFFC;
                outl(0xCF8, addr | 0x04); let cmd = inl(0xCFC); outl(0xCFC, cmd | 0x5);
                let nam = bar0 as u16; let nabm = bar1 as u16;
                if nam==0 || nabm==0 { return false; }
                outw(nam + 0x00, 0);
                outw(nam + 0x02, 0x0000);
                outw(nam + 0x18, 0x0808);
                outw(nam + 0x2C, 48000);
                for i in 0..32usize {
                    for j in 0..256usize {
                        let t = (i*256+j) as u16;
                        let v: i16 = if (t / 32) % 2 == 0 { 4000 } else { -4000 };
                        PCM_BUF.0[i][j] = v as u16;
                    }
                    let phys = crate::net::e1000::virt_to_phys((&raw const PCM_BUF.0[i][0]) as *const _ as u64) as u32;
                    BDL.0[i][0] = phys;
                    BDL.0[i][1] = 256u32;
                    if i==31 { BDL.0[i][1] |= 1<<14; }
                }
                let bdl_phys = crate::net::e1000::virt_to_phys((&raw const BDL.0) as *const _ as u64) as u32;
                outl((nabm as u16 + 0x10) as u16, bdl_phys);
                outb((nabm as u16 + 0x15) as u16, 31);
                outb((nabm as u16 + 0x1B) as u16, 0x1D);
                return true;
            }
        }}}
        false
    }
}
