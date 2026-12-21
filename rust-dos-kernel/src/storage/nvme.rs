//! NVMe PCIe (Admin/IO queues) - driver real mínimo para QEMU.
//! Adaptado de redox-os/drivers nvmed a no_std monolítico.
use core::ptr::{read_volatile, write_volatile};
use core::sync::atomic::{fence, Ordering};
use super::{BlockDevice, BlockDeviceInfo};
use crate::net::e1000::virt_to_phys;

#[repr(C, packed)]
struct NvmeRegs {
    cap_lo: u32, cap_hi: u32, vs:u32, intms:u32, intmc:u32, cc:u32, _rsvd:u32, csts:u32,
    nssr:u32, aqa:u32, asq_lo:u32, asq_hi:u32, acq_lo:u32, acq_hi:u32,
}
#[derive(Clone, Copy, Debug, Default)]
#[repr(C, packed)]
struct NvmeCmd { opcode:u8, flags:u8, cid:u16, nsid:u32, _rsvd:u64, mptr:u64, dptr:[u64;2], cdw10:u32, cdw11:u32, cdw12:u32, cdw13:u32, cdw14:u32, cdw15:u32 }
#[derive(Clone, Copy, Debug, Default)]
#[repr(C, packed)]
struct NvmeComp { dw0:u32, _rsvd:u32, sq_head:u16, sq_id:u16, cid:u16, status:u16 }

#[repr(align(4096))] struct A<T>(T);
static mut ASQ: A<[NvmeCmd; 64]> = A([NvmeCmd{opcode:0,flags:0,cid:0,nsid:0,_rsvd:0,mptr:0,dptr:[0;2],cdw10:0,cdw11:0,cdw12:0,cdw13:0,cdw14:0,cdw15:0};64]);
static mut ACQ: A<[NvmeComp; 64]> = A([NvmeComp{dw0:0,_rsvd:0,sq_head:0,sq_id:0,cid:0,status:0};64]);
static mut IOSQ: A<[NvmeCmd; 64]> = A([NvmeCmd{opcode:0,flags:0,cid:0,nsid:0,_rsvd:0,mptr:0,dptr:[0;2],cdw10:0,cdw11:0,cdw12:0,cdw13:0,cdw14:0,cdw15:0};64]);
static mut IOCQ: A<[NvmeComp; 64]> = A([NvmeComp{dw0:0,_rsvd:0,sq_head:0,sq_id:0,cid:0,status:0};64]);
static mut ID_BUF: A<[u8; 4096]> = A([0;4096]);
static mut DMA_BUF: A<[u8; 8192]> = A([0;8192]);

fn rd32(p:u64)->u32{ unsafe{read_volatile(p as *const u32)} }
fn wr32(p:u64,v:u32){ unsafe{write_volatile(p as *mut u32, v)} }
fn rd64(p:u64)->u64{ (rd32(p) as u64) | ((rd32(p+4) as u64)<<32) }

pub struct NvmeNs { pub bar0: u64, pub nsid: u32, pub sectors: u64, pub ready: bool, pub asq_tail:u16, pub acq_head:u16, pub acq_phase:bool, pub iosq_tail:u16, pub iocq_head:u16, pub iocq_phase:bool, pub db_stride:u32, pub cid:u16 }

impl NvmeNs {
    pub unsafe fn probe(bar0: u64) -> Result<Self, &'static str> {
        let mut dev = Self { bar0, nsid:1, sectors:0, ready:false, asq_tail:0, acq_head:0, acq_phase:true, iosq_tail:0, iocq_head:0, iocq_phase:true, db_stride:0, cid:1 };
        dev.init()?;
        dev.ready = true;
        Ok(dev)
    }

    unsafe fn reg(&self, off:u64)->u64{ self.bar0 + off }
    unsafe fn wait_csts(&self, bit0: bool) -> Result<(), &'static str> {
        for _ in 0..5_000_000u32 { let c = rd32(self.reg(0x1C)); if ((c&1)!=0) == bit0 { return Ok(());} core::hint::spin_loop(); }
        Err("NVMe: CSTS timeout")
    }

    unsafe fn init(&mut self) -> Result<(), &'static str> {
        let cap = rd64(self.reg(0x00));
        self.db_stride = 4 << (((cap>>32) & 0xF) as u32); // CAP.DSTRD
        // disable
        let mut cc = rd32(self.reg(0x14));
        cc &= !1;
        wr32(self.reg(0x14), cc);
        self.wait_csts(false)?;
        // clear queues
        core::ptr::write_bytes(&mut ASQ.0 as *mut _ as *mut u8, 0, core::mem::size_of_val(&ASQ.0));
        core::ptr::write_bytes(&mut ACQ.0 as *mut _ as *mut u8, 0, core::mem::size_of_val(&ACQ.0));
        core::ptr::write_bytes(&mut IOSQ.0 as *mut _ as *mut u8, 0, core::mem::size_of_val(&IOSQ.0));
        core::ptr::write_bytes(&mut IOCQ.0 as *mut _ as *mut u8, 0, core::mem::size_of_val(&IOCQ.0));
        let asq = virt_to_phys((&raw const ASQ.0) as *const _ as u64);
        let acq = virt_to_phys((&raw const ACQ.0) as *const _ as u64);
        // AQA: ACQS/ASQS (0-based)
        let aqa = ((63u32) << 16) | 63u32;
        wr32(self.reg(0x24), aqa);
        wr32(self.reg(0x28), asq as u32); wr32(self.reg(0x2C), (asq>>32) as u32);
        wr32(self.reg(0x30), acq as u32); wr32(self.reg(0x34), (acq>>32) as u32);
        // enable: CC.EN=1, CSS=0, MPS=0, IOSQES=6, IOCQES=4
        cc = 1 | (6<<16) | (4<<20);
        wr32(self.reg(0x14), cc);
        self.wait_csts(true)?;
        self.asq_tail=0; self.acq_head=0; self.acq_phase=true;

        // Identify namespace 1
        self.identify_ns()?;
        // Create IO CQ (id=1)
        let iocq = virt_to_phys((&raw const IOCQ.0) as *const _ as u64);
        let cid = self.next_cid();
        self.admin_cmd(NvmeCmd{opcode:0x05, cid, nsid:0, dptr:[iocq,0], cdw10: ((64-1)<<16)|1, cdw11: 1 /*PC+IEN*/, ..Default::default()})?;
        // Create IO SQ (id=1)
        let iosq = virt_to_phys((&raw const IOSQ.0) as *const _ as u64);
        let cid = self.next_cid();
        self.admin_cmd(NvmeCmd{opcode:0x01, cid, nsid:0, dptr:[iosq,0], cdw10: ((64-1)<<16)|1, cdw11: (1u32<<16)|1 /*CQID=1,PC*/, ..Default::default()})?;
        self.iosq_tail=0; self.iocq_head=0; self.iocq_phase=true;
        Ok(())
    }

    fn next_cid(&mut self)->u16 { let c=self.cid; self.cid=self.cid.wrapping_add(1); if self.cid==0{self.cid=1;} c }

    unsafe fn admin_cmd(&mut self, mut cmd: NvmeCmd) -> Result<(), &'static str> {
        if cmd.cid==0 { cmd.cid = self.next_cid(); }
        let slot = self.asq_tail as usize;
        ASQ.0[slot] = cmd;
        fence(Ordering::SeqCst);
        self.asq_tail = (self.asq_tail + 1) % 64;
        wr32(self.reg(0x1000), self.asq_tail as u32); // SQ0 tail doorbell
        // wait completion
        for _ in 0..5_000_000u32 {
            let entry = read_volatile(&ACQ.0[self.acq_head as usize]);
            let phase = ((entry.status & 1) != 0);
            if phase == self.acq_phase {
                let sc = (entry.status >> 1) & 0xFF;
                let sct = (entry.status >> 9) & 0x7;
                self.acq_head = (self.acq_head + 1) % 64;
                if self.acq_head == 0 { self.acq_phase = !self.acq_phase; }
                wr32(self.reg(0x1000 + self.db_stride as u64), self.acq_head as u32); // CQ0 head doorbell
                if sct==0 && sc==0 { return Ok(()); } else { return Err("NVMe: admin cmd error"); }
            }
            core::hint::spin_loop();
        }
        Err("NVMe: admin timeout")
    }

    unsafe fn io_cmd(&mut self, mut cmd: NvmeCmd) -> Result<(), &'static str> {
        if cmd.cid==0 { cmd.cid = self.next_cid(); }
        let slot = self.iosq_tail as usize;
        IOSQ.0[slot] = cmd;
        fence(Ordering::SeqCst);
        self.iosq_tail = (self.iosq_tail + 1) % 64;
        let stride = self.db_stride as u64;
        wr32(self.reg(0x1000 + 2*stride), self.iosq_tail as u32); // SQ1 tail
        for _ in 0..5_000_000u32 {
            let entry = read_volatile(&IOCQ.0[self.iocq_head as usize]);
            let phase = ((entry.status & 1) != 0);
            if phase == self.iocq_phase {
                let sc = (entry.status >> 1) & 0xFF;
                let sct = (entry.status >> 9) & 0x7;
                self.iocq_head = (self.iocq_head + 1) % 64;
                if self.iocq_head == 0 { self.iocq_phase = !self.iocq_phase; }
                wr32(self.reg(0x1000 + 3*stride), self.iocq_head as u32); // CQ1 head
                if sct==0 && sc==0 { return Ok(()); } else { return Err("NVMe: io cmd error"); }
            }
            core::hint::spin_loop();
        }
        Err("NVMe: io timeout")
    }

    unsafe fn identify_ns(&mut self) -> Result<(), &'static str> {
        let idp = virt_to_phys((&raw const ID_BUF.0) as *const _ as u64);
        core::ptr::write_bytes(&mut ID_BUF.0 as *mut _ as *mut u8, 0, 4096);
        // Identify namespace (CNS=0, nsid=1)
        let cid = self.next_cid();
        self.admin_cmd(NvmeCmd{opcode:0x06, cid, nsid:1, dptr:[idp,0], cdw10:0, ..Default::default()})?;
        let nsze = u64::from_le_bytes(ID_BUF.0[0..8].try_into().unwrap());
        let lbaf0 = u32::from_le_bytes(ID_BUF.0[128..132].try_into().unwrap());
        let lbads = ((lbaf0 >> 16) & 0xFF) as u32;
        let bsize = if lbads >= 9 { 1u64 << lbads } else { 512 };
        self.sectors = if nsze > 0 { nsze * (bsize / 512) } else { 0 };
        Ok(())
    }
}

impl BlockDevice for NvmeNs {
    fn info(&self) -> BlockDeviceInfo { BlockDeviceInfo { name:"NVMe", sector_size:512, total_sectors:self.sectors, writable:true } }
    fn read_sectors(&mut self, lba:u64, count:u32, out:&mut [u8]) -> Result<(), &'static str> {
        if !self.ready { return Err("NVMe: no inicializado"); }
        let mut done=0u32;
        while done < count {
            let chunk = core::cmp::min(count-done, 16) as u16;
            let bytes = chunk as usize * 512;
            let bufp = unsafe { virt_to_phys((&raw const DMA_BUF.0) as *const _ as u64) };
            let cmd = NvmeCmd{ opcode:0x02, cid:0, nsid:1, dptr:[bufp,0], cdw10:(lba+done as u64) as u32, cdw11:((lba+done as u64)>>32) as u32, cdw12: (chunk as u32 - 1), ..Default::default() };
            unsafe { self.io_cmd(cmd)?; out[done as usize*512 .. done as usize*512 + bytes].copy_from_slice(&DMA_BUF.0[..bytes]); }
            done += chunk as u32;
        }
        Ok(())
    }
    fn write_sectors(&mut self, lba:u64, count:u32, data:&[u8]) -> Result<(), &'static str> {
        if !self.ready { return Err("NVMe: no inicializado"); }
        let mut done=0u32;
        while done < count {
            let chunk = core::cmp::min(count-done, 16) as u16;
            let bytes = chunk as usize * 512;
            unsafe { DMA_BUF.0[..bytes].copy_from_slice(&data[done as usize*512 .. done as usize*512 + bytes]); }
            let bufp = unsafe { virt_to_phys((&raw const DMA_BUF.0) as *const _ as u64) };
            let cmd = NvmeCmd{ opcode:0x01, cid:0, nsid:1, dptr:[bufp,0], cdw10:(lba+done as u64) as u32, cdw11:((lba+done as u64)>>32) as u32, cdw12: (chunk as u32 - 1), ..Default::default() };
            unsafe { self.io_cmd(cmd)?; }
            done += chunk as u32;
        }
        Ok(())
    }
}

impl crate::fs::BlockDevice for NvmeNs {
    fn read_sector(&mut self, lba: u64, buf: &mut [u8; 512]) -> Result<(), &'static str> {
        let mut tmp=[0u8;512];
        <Self as super::BlockDevice>::read_sectors(self, lba, 1, &mut tmp)?;
        buf.copy_from_slice(&tmp); Ok(())
    }
    fn write_sector(&mut self, lba: u64, buf: &[u8; 512]) -> Result<(), &'static str> {
        <Self as super::BlockDevice>::write_sectors(self, lba, 1, buf)
    }
}
