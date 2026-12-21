//! Probe PCI de controladores de almacenamiento (solo identificación).
use crate::arch::io::{outl, inl};

fn pci_read(bus:u8, dev:u8, func:u8, off:u8) -> u32 {
    let addr = (1u32<<31) | ((bus as u32)<<16) | ((dev as u32)<<11) | ((func as u32)<<8) | ((off as u32)&0xFC);
    unsafe { outl(0xCF8, addr); inl(0xCFC) }
}

#[derive(Clone,Copy,Debug)]
pub struct PciDev { pub bus:u8, pub dev:u8, pub func:u8, pub vendor:u16, pub device:u16, pub class:u8, pub subclass:u8, pub progif:u8 }

pub fn scan_storage(out:&mut [PciDev]) -> usize {
    let mut n=0usize;
    for bus in 0u8..=32 {
        for dev in 0u8..32 {
            for func in 0u8..8 {
                let id = pci_read(bus,dev,func,0);
                let vendor = (id & 0xFFFF) as u16;
                if vendor == 0xFFFF { if func==0 { continue; } else { continue; } }
                let classreg = pci_read(bus,dev,func,0x08);
                let class = ((classreg >> 24) & 0xFF) as u8;
                let subclass = ((classreg >> 16) & 0xFF) as u8;
                let progif = ((classreg >> 8) & 0xFF) as u8;
                if class == 0x01 {
                    if n < out.len() {
                        let did = ((id>>16)&0xFFFF) as u16;
                        out[n]=PciDev{bus,dev,func,vendor,device:did,class,subclass,progif};
                        n+=1;
                    }
                }
                if func==0 { let _ = pci_read(bus,dev,func,0x0C); }
            }
        }
    }
    n
}

pub fn pci_read_u16(bus:u8, dev:u8, func:u8, off:u8) -> u16 {
    let v = pci_read(bus,dev,func,off & 0xFC);
    ((v >> ((off & 2) * 8)) & 0xFFFF) as u16
}
pub fn pci_write(bus:u8, dev:u8, func:u8, off:u8, val:u32) {
    let addr = (1u32<<31) | ((bus as u32)<<16) | ((dev as u32)<<11) | ((func as u32)<<8) | ((off as u32)&0xFC);
    unsafe { outl(0xCF8, addr); outl(0xCFC, val); }
}
pub fn pci_enable(bus:u8,dev:u8,func:u8){
    let cmd = pci_read(bus,dev,func,0x04);
    pci_write(bus,dev,func,0x04, cmd | 0x6); // mem + bus master
}
pub fn pci_bar(bus:u8,dev:u8,func:u8,idx:u8)->u64{
    let lo = pci_read(bus,dev,func,0x10 + idx*4);
    if lo & 0x4 == 0x4 { // 64-bit
        let hi = pci_read(bus,dev,func,0x10 + idx*4 + 4);
        ((hi as u64) << 32) | ((lo as u64) & !0xFu64)
    } else {
        ((lo as u64) & !0xFu64)
    }
}
