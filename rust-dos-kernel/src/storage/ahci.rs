//! AHCI/SATA (MMIO HBA) - port real (DMA) para QEMU/ICH9.
//! Basado en la estructura de redox-os/drivers ahcid, adaptado a no_std monolítico.
use core::ptr::{read_volatile, write_volatile};
use core::sync::atomic::{fence, Ordering};
use super::{BlockDevice, BlockDeviceInfo};
use crate::net::e1000::virt_to_phys;

const ATA_CMD_READ_DMA_EXT: u8 = 0x25;
const ATA_CMD_WRITE_DMA_EXT: u8 = 0x35;
const ATA_CMD_IDENTIFY: u8 = 0xEC;

const HBA_PxCMD_ST: u32  = 1 << 0;
const HBA_PxCMD_FRE: u32 = 1 << 4;
const HBA_PxCMD_FR: u32  = 1 << 14;
const HBA_PxCMD_CR: u32  = 1 << 15;
const HBA_PxIS_TFES: u32 = 1 << 30;

#[repr(C, packed)]
#[derive(Clone, Copy, Default)]
struct HbaCmdHeader {
    flags: u16, prdtl: u16, prdbc: u32,
    ctba_low: u32, ctba_high: u32, rsv: [u32; 4],
}
#[repr(C, packed)]
#[derive(Clone, Copy, Default)]
struct HbaPrdtEntry { dba_low:u32, dba_high:u32, rsv0:u32, dbc:u32 }
#[repr(C, packed)]
#[derive(Clone, Copy)]
struct HbaCmdTable {
    cfis: [u8; 64], acmd: [u8; 16], _rsv: [u8; 48],
    prdt: [HbaPrdtEntry; 8],
}
impl Default for HbaCmdTable {
    fn default() -> Self { Self { cfis:[0;64], acmd:[0;16], _rsv:[0;48], prdt:[HbaPrdtEntry{dba_low:0,dba_high:0,rsv0:0,dbc:0};8] } }
}
#[repr(C, packed)]
#[derive(Clone, Copy, Default)]
struct FisRegH2D {
    fis_type:u8, pmport:u8, command:u8, featurel:u8,
    lba0:u8, lba1:u8, lba2:u8, device:u8,
    lba3:u8, lba4:u8, lba5:u8, featureh:u8,
    countl:u8, counth:u8, icc:u8, control:u8, rsv:[u8;4],
}

#[repr(align(1024))]
struct Align1024<T>(T);
#[repr(align(256))]
struct Align256<T>(T);
#[repr(align(4096))]
struct Align4096<T>(T);

static mut CMD_LIST: Align1024<[HbaCmdHeader; 32]> = Align1024([HbaCmdHeader{flags:0,prdtl:0,prdbc:0,ctba_low:0,ctba_high:0,rsv:[0;4]};32]);
static mut FIS_AREA: Align256<[u8; 256]> = Align256([0;256]);
static mut CMD_TBL:  Align4096<HbaCmdTable> = Align4096(HbaCmdTable { cfis:[0;64], acmd:[0;16], _rsv:[0;48], prdt:[HbaPrdtEntry{dba_low:0,dba_high:0,rsv0:0,dbc:0};8] });
static mut DMA_BUF:  Align4096<[u8; 8192]> = Align4096([0;8192]);

fn mmio_r32(base:u64, off:u32) -> u32 { unsafe { read_volatile((base + off as u64) as *const u32) } }
fn mmio_w32(base:u64, off:u32, v:u32) { unsafe { write_volatile((base + off as u64) as *mut u32, v) } }

pub struct AhciPort {
    pub abar: u64,
    pub port: u8,
    pub sectors: u64,
    pub ready: bool,
}

impl AhciPort {
    pub unsafe fn probe(abar: u64, port: u8) -> Result<Self, &'static str> {
        if abar == 0 || abar == 0xFFFF_FFFF_FFFF_FFFF { return Err("AHCI: ABAR invalido"); }
        let mut dev = Self { abar, port, sectors:0, ready:false };
        dev.init_port()?;
        dev.identify()?;
        dev.ready = true;
        Ok(dev)
    }

    unsafe fn port_base(&self) -> u64 { self.abar + 0x100 + (self.port as u64) * 0x80 }

    unsafe fn stop_cmd(&mut self) {
        let p = self.port_base();
        let mut cmd = mmio_r32(p, 0x18); // PxCMD
        cmd &= !HBA_PxCMD_ST;
        mmio_w32(p, 0x18, cmd);
        // clear FRE
        cmd = mmio_r32(p, 0x18);
        cmd &= !HBA_PxCMD_FRE;
        mmio_w32(p, 0x18, cmd);
        // wait FR/CR clear
        for _ in 0..1_000_000 {
            let c = mmio_r32(p, 0x18);
            if (c & (HBA_PxCMD_FR|HBA_PxCMD_CR)) == 0 { break; }
            core::hint::spin_loop();
        }
    }

    unsafe fn start_cmd(&mut self) {
        let p = self.port_base();
        for _ in 0..1_000_000 { if (mmio_r32(p, 0x18) & HBA_PxCMD_CR) == 0 { break; } core::hint::spin_loop(); }
        let mut cmd = mmio_r32(p, 0x18);
        cmd |= HBA_PxCMD_FRE;
        cmd |= HBA_PxCMD_ST;
        mmio_w32(p, 0x18, cmd);
    }

    unsafe fn init_port(&mut self) -> Result<(), &'static str> {
        let p = self.port_base();
        let ssts = mmio_r32(p, 0x28);
        let det = ssts & 0x0F;
        if det != 3 { return Err("AHCI: no device"); }
        self.stop_cmd();
        // zero DMA areas
        core::ptr::write_bytes(&mut CMD_LIST.0 as *mut _ as *mut u8, 0, core::mem::size_of::<[HbaCmdHeader;32]>());
        core::ptr::write_bytes(&mut FIS_AREA.0 as *mut _ as *mut u8, 0, 256);
        core::ptr::write_bytes(&mut CMD_TBL.0 as *mut _ as *mut u8, 0, core::mem::size_of::<HbaCmdTable>());

        let clb = virt_to_phys((&raw const CMD_LIST.0) as *const _ as u64);
        let fb  = virt_to_phys((&raw const FIS_AREA.0) as *const _ as u64);
        let ctba= virt_to_phys((&raw const CMD_TBL.0) as *const _ as u64);
        mmio_w32(p, 0x00, clb as u32); mmio_w32(p, 0x04, (clb>>32) as u32);
        mmio_w32(p, 0x08, fb as u32);  mmio_w32(p, 0x0C, (fb>>32) as u32);
        CMD_LIST.0[0].ctba_low = ctba as u32;
        CMD_LIST.0[0].ctba_high = (ctba>>32) as u32;
        CMD_LIST.0[0].prdtl = 1;

        // clear serr/is
        mmio_w32(p, 0x30, mmio_r32(p, 0x30));
        mmio_w32(p, 0x10, mmio_r32(p, 0x10));
        // enable interrupts bits (not used) and start
        mmio_w32(p, 0x14, 0);
        self.start_cmd();
        Ok(())
    }

    unsafe fn issue(&mut self, cmd:u8, lba:u64, count:u16, write:bool) -> Result<(), &'static str> {
        let p = self.port_base();
        // clear IS
        mmio_w32(p, 0x10, 0xFFFF_FFFF);
        // build cmd header/table
        CMD_LIST.0[0].flags = (core::mem::size_of::<FisRegH2D>()/4) as u16 | (if write { 1<<6 } else { 0 });
        CMD_LIST.0[0].prdtl = 1;
        CMD_LIST.0[0].prdbc = 0;
        let ctba= virt_to_phys((&raw const CMD_TBL.0) as *const _ as u64);
        CMD_LIST.0[0].ctba_low = ctba as u32;
        CMD_LIST.0[0].ctba_high = (ctba>>32) as u32;
        core::ptr::write_bytes(&mut CMD_TBL.0 as *mut _ as *mut u8, 0, core::mem::size_of::<HbaCmdTable>());
        let buf_phys = virt_to_phys((&raw const DMA_BUF.0) as *const _ as u64);
        CMD_TBL.0.prdt[0].dba_low = buf_phys as u32;
        CMD_TBL.0.prdt[0].dba_high = (buf_phys>>32) as u32;
        let bytes = (count as u32) * 512;
        CMD_TBL.0.prdt[0].dbc = (bytes - 1) | (1<<31);

        let fis = &mut *(CMD_TBL.0.cfis.as_mut_ptr() as *mut FisRegH2D);
        *fis = FisRegH2D::default();
        fis.fis_type = 0x27; // FIS_REG_H2D
        fis.pmport = 1<<7;   // C bit
        fis.command = cmd;
        fis.lba0 = (lba & 0xFF) as u8;
        fis.lba1 = ((lba>>8) & 0xFF) as u8;
        fis.lba2 = ((lba>>16) & 0xFF) as u8;
        fis.device = 1<<6; // LBA mode
        fis.lba3 = ((lba>>24) & 0xFF) as u8;
        fis.lba4 = ((lba>>32) & 0xFF) as u8;
        fis.lba5 = ((lba>>40) & 0xFF) as u8;
        fis.countl = (count & 0xFF) as u8;
        fis.counth = ((count>>8) & 0xFF) as u8;

        // wait not busy
        for _ in 0..1_000_000 {
            let tfd = mmio_r32(p, 0x20);
            if (tfd & 0x88) == 0 { break; } // BSY/DRQ
            core::hint::spin_loop();
        }
        fence(Ordering::SeqCst);
        mmio_w32(p, 0x38, 1); // PxCI slot 0
        // wait completion
        for _ in 0..5_000_000u32 {
            let ci = mmio_r32(p, 0x38);
            let is = mmio_r32(p, 0x10);
            if (is & HBA_PxIS_TFES) != 0 { return Err("AHCI: TFES"); }
            if (ci & 1) == 0 { return Ok(()); }
            core::hint::spin_loop();
        }
        Err("AHCI: timeout")
    }

    unsafe fn identify(&mut self) -> Result<(), &'static str> {
        self.issue(ATA_CMD_IDENTIFY, 0, 1, false)?;
        let buf = &DMA_BUF.0;
        let w = |i:usize| -> u16 { u16::from_le_bytes([buf[i*2], buf[i*2+1]]) };
        let sectors = (w(100) as u64) | ((w(101) as u64) << 16) | ((w(102) as u64) << 32) | ((w(103) as u64) << 48);
        self.sectors = if sectors != 0 { sectors } else { (w(60) as u64) | ((w(61) as u64) << 16) };
        Ok(())
    }
}

impl BlockDevice for AhciPort {
    fn info(&self) -> BlockDeviceInfo { BlockDeviceInfo { name:"AHCI", sector_size:512, total_sectors:self.sectors, writable:true } }
    fn read_sectors(&mut self, lba:u64, count:u32, out:&mut [u8]) -> Result<(), &'static str> {
        if !self.ready { return Err("AHCI: no inicializado"); }
        let mut done = 0u32;
        while done < count {
            let chunk = core::cmp::min(count-done, 16) as u16; // 8KB
            let bytes = chunk as usize * 512;
            unsafe { self.issue(ATA_CMD_READ_DMA_EXT, lba+done as u64, chunk, false)?; 
                out[done as usize*512 .. done as usize*512 + bytes].copy_from_slice(&DMA_BUF.0[..bytes]);
            }
            done += chunk as u32;
        }
        Ok(())
    }
    fn write_sectors(&mut self, lba:u64, count:u32, data:&[u8]) -> Result<(), &'static str> {
        if !self.ready { return Err("AHCI: no inicializado"); }
        let mut done = 0u32;
        while done < count {
            let chunk = core::cmp::min(count-done, 16) as u16;
            let bytes = chunk as usize * 512;
            unsafe {
                DMA_BUF.0[..bytes].copy_from_slice(&data[done as usize*512 .. done as usize*512 + bytes]);
                self.issue(ATA_CMD_WRITE_DMA_EXT, lba+done as u64, chunk, true)?;
            }
            done += chunk as u32;
        }
        Ok(())
    }
}


impl crate::fs::BlockDevice for AhciPort {
    fn read_sector(&mut self, lba: u64, buf: &mut [u8; 512]) -> Result<(), &'static str> {
        let mut tmp = [0u8;512];
        <Self as super::BlockDevice>::read_sectors(self, lba, 1, &mut tmp)?;
        buf.copy_from_slice(&tmp);
        Ok(())
    }
    fn write_sector(&mut self, lba: u64, buf: &[u8; 512]) -> Result<(), &'static str> {
        <Self as super::BlockDevice>::write_sectors(self, lba, 1, buf)
    }
}
