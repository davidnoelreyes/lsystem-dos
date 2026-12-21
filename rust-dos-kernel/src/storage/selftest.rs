//! Selftest de storage DMA (AHCI/NVMe/VirtIO-blk) para QEMU.
use core::fmt::Write;
use crate::arch::serial::SerialPort;
use super::BlockDevice;
use crate::arch::io::{outl, inl};

fn pci_read(bus:u8, dev:u8, func:u8, off:u8) -> u32 {
    let addr = (1u32<<31) | ((bus as u32)<<16) | ((dev as u32)<<11) | ((func as u32)<<8) | ((off as u32)&0xFC);
    unsafe { outl(0xCF8, addr); inl(0xCFC) }
}
fn pci_write(bus:u8, dev:u8, func:u8, off:u8, val:u32) {
    let addr = (1u32<<31) | ((bus as u32)<<16) | ((dev as u32)<<11) | ((func as u32)<<8) | ((off as u32)&0xFC);
    unsafe { outl(0xCF8, addr); outl(0xCFC, val); }
}

pub unsafe fn run() {
    let mut s = SerialPort::com1();
    for bus in 0u8..=32 { for dev in 0u8..32 { for func in 0u8..8 {
        let id = pci_read(bus,dev,func,0);
        let vendor = (id & 0xFFFF) as u16;
        if vendor == 0xFFFF { continue; }
        let did = ((id>>16)&0xFFFF) as u16;
        let classreg = pci_read(bus,dev,func,0x08);
        let class = ((classreg >> 24) & 0xFF) as u8;
        let subclass = ((classreg >> 16) & 0xFF) as u8;
        let progif = ((classreg >> 8) & 0xFF) as u8;

        // AHCI: 01:06 prog_if 01
        if class == 0x01 && subclass == 0x06 && progif == 0x01 {
            let abar = (pci_read(bus,dev,func,0x24) as u64) & 0xFFFF_FFF0;
            let cmd = pci_read(bus,dev,func,0x04); pci_write(bus,dev,func,0x04, cmd | 0x06);
            match super::ahci::AhciPort::probe(abar, 0) {
                Ok(mut d) => {
                    let info = d.info();
                    let mut buf=[0u8;512]; let mut wb=[0u8;512];
                    let ok_r = d.read_sectors(0,1,&mut buf).is_ok();
                    wb.copy_from_slice(&buf); wb[0]^=0x5A;
                    let ok_w = d.write_sectors(0,1,&wb).is_ok();
                    let mut rb=[0u8;512]; let ok_v = d.read_sectors(0,1,&mut rb).is_ok() && rb[0]==wb[0];
                    let _ = d.write_sectors(0,1,&buf);
                    let _ = writeln!(s, "[STORAGE] AHCI sectors={} read={} write={} verify={}", info.total_sectors, ok_r, ok_w, ok_v);
                    if ok_r && ok_w && ok_v { let _ = writeln!(s, "[OK] AHCI BlockDevice: lectura/escritura DMA verificada"); }
                }
                Err(e) => { let _ = writeln!(s, "[WARN] AHCI probe: {}", e); }
            }
        }
        // NVMe: 01:08
        if class == 0x01 && subclass == 0x08 {
            let bar0_lo = (pci_read(bus,dev,func,0x10) as u64) & 0xFFFF_FFF0;
            let bar0_hi = pci_read(bus,dev,func,0x14) as u64;
            let bar0 = bar0_lo | (bar0_hi<<32);
            let cmd = pci_read(bus,dev,func,0x04); pci_write(bus,dev,func,0x04, cmd | 0x06);
            match super::nvme::NvmeNs::probe(bar0) {
                Ok(mut d) => {
                    let info=d.info();
                    let mut buf=[0u8;512]; let mut wb=[0u8;512];
                    let ok_r = d.read_sectors(0,1,&mut buf).is_ok();
                    wb.copy_from_slice(&buf); wb[0]^=0xA5;
                    let ok_w = d.write_sectors(0,1,&wb).is_ok();
                    let mut rb=[0u8;512]; let ok_v = d.read_sectors(0,1,&mut rb).is_ok() && rb[0]==wb[0];
                    let _ = d.write_sectors(0,1,&buf);
                    let _ = writeln!(s, "[STORAGE] NVMe sectors={} read={} write={} verify={}", info.total_sectors, ok_r, ok_w, ok_v);
                    if ok_r && ok_w && ok_v { let _ = writeln!(s, "[OK] NVMe BlockDevice: lectura/escritura Queue/PRP verificada"); }
                }
                Err(e) => { let _ = writeln!(s, "[WARN] NVMe probe: {}", e); }
            }
        }
        // VirtIO-blk: 1AF4:1001/1042
        if vendor == 0x1AF4 && (did == 0x1001 || did == 0x1042) {
            let bar0 = pci_read(bus,dev,func,0x10);
            let io_base = (bar0 & 0xFFFC) as u16;
            let cmd = pci_read(bus,dev,func,0x04); pci_write(bus,dev,func,0x04, cmd | 0x05);
            if io_base != 0 {
                match super::virtio_blk::VirtioBlk::probe(io_base) {
                    Ok(mut d) => {
                        let info=d.info();
                        let mut buf=[0u8;512]; let mut wb=[0u8;512];
                        let ok_r = d.read_sectors(0,1,&mut buf).is_ok();
                        wb.copy_from_slice(&buf); wb[0]^=0x3C;
                        let ok_w = d.write_sectors(0,1,&wb).is_ok();
                        let mut rb=[0u8;512]; let ok_v = d.read_sectors(0,1,&mut rb).is_ok() && rb[0]==wb[0];
                        let _ = d.write_sectors(0,1,&buf);
                        let _ = writeln!(s, "[STORAGE] VirtIO-blk sectors={} read={} write={} verify={}", info.total_sectors, ok_r, ok_w, ok_v);
                        if ok_r && ok_w && ok_v { let _ = writeln!(s, "[OK] VirtIO-Blk BlockDevice: lectura/escritura Virtqueue verificada"); }
                    }
                    Err(e) => { let _ = writeln!(s, "[WARN] VirtIO-blk probe: {}", e); }
                }
            }
        }
    }}}
}
