//! VirtIO-blk (legacy PCI) - driver real mínimo para QEMU.
use core::sync::atomic::{fence, Ordering};
use super::{BlockDevice, BlockDeviceInfo};
use crate::net::e1000::virt_to_phys;

const VIRTIO_STATUS_ACK: u8 = 1;
const VIRTIO_STATUS_DRV: u8 = 2;
const VIRTIO_STATUS_DRV_OK: u8 = 4;
const VIRTIO_STATUS_FEAT_OK: u8 = 8;
const VIRTIO_BLK_T_IN: u32 = 0;
const VIRTIO_BLK_T_OUT: u32 = 1;

#[repr(C)] #[derive(Clone, Copy, Default)]
struct VqDesc { addr:u64, len:u32, flags:u16, next:u16 }
#[repr(C)] #[derive(Clone, Copy, Default)]
struct VqUsedElem { id:u32, len:u32 }
#[repr(C)] #[derive(Clone, Copy, Default)] struct BlkReq { typ:u32, reserved:u32, sector:u64 }

#[repr(align(4096))] struct A<T>(T);
static mut VQMEM: A<[u8; 16384]> = A([0;16384]); // 4 pages
static mut REQ: A<BlkReq> = A(BlkReq{typ:0,reserved:0,sector:0});
static mut DMA_BUF: A<[u8; 8192]> = A([0;8192]);
static mut STATUS: A<[u8;1]> = A([0xFF]);

fn outb(port:u16, v:u8){ unsafe{core::arch::asm!("out dx, al", in("dx") port, in("al") v, options(nostack,preserves_flags));} }
fn inb(port:u16)->u8{ let v:u8; unsafe{core::arch::asm!("in al, dx", in("dx") port, out("al") v, options(nostack,preserves_flags));} v }
fn outw(port:u16, v:u16){ unsafe{core::arch::asm!("out dx, ax", in("dx") port, in("ax") v, options(nostack,preserves_flags));} }
fn inw(port:u16)->u16{ let v:u16; unsafe{core::arch::asm!("in ax, dx", in("dx") port, out("ax") v, options(nostack,preserves_flags));} v }
fn outl(port:u16, v:u32){ unsafe{core::arch::asm!("out dx, eax", in("dx") port, in("eax") v, options(nostack,preserves_flags));} }
fn inl(port:u16)->u32{ let v:u32; unsafe{core::arch::asm!("in eax, dx", in("dx") port, out("eax") v, options(nostack,preserves_flags));} v }

fn align_up(v: usize, a: usize) -> usize { (v + a - 1) & !(a-1) }

pub struct VirtioBlk { pub io_base: u16, pub sectors: u64, pub ready: bool, pub last_used: u16, pub qsz: u16 }

impl VirtioBlk {
    pub unsafe fn probe(io_base: u16) -> Result<Self, &'static str> {
        let mut dev = Self { io_base, sectors:0, ready:false, last_used:0, qsz:0 };
        dev.init()?; dev.ready = true; Ok(dev)
    }

    unsafe fn vq_base(&self) -> *mut u8 { (&raw mut VQMEM.0) as *mut u8 }
    unsafe fn desc_ptr(&self, i:u16) -> *mut VqDesc { (self.vq_base() as *mut VqDesc).add(i as usize) }
    unsafe fn avail_base(&self) -> *mut u8 { self.vq_base().add(16 * self.qsz as usize) }
    unsafe fn avail_idx_ptr(&self) -> *mut u16 { (self.avail_base().add(2)) as *mut u16 }
    unsafe fn avail_ring_ptr(&self, i:u16) -> *mut u16 { (self.avail_base().add(4 + 2*i as usize)) as *mut u16 }
    unsafe fn used_base(&self) -> *mut u8 {
        let avail_sz = 4 + 2*self.qsz as usize + 2;
        let off = align_up(16*self.qsz as usize + avail_sz, 4096);
        self.vq_base().add(off)
    }
    unsafe fn used_idx_ptr(&self) -> *mut u16 { (self.used_base().add(2)) as *mut u16 }

    unsafe fn init(&mut self) -> Result<(), &'static str> {
        let base = self.io_base;
        outb(base+18, 0);
        outb(base+18, VIRTIO_STATUS_ACK);
        outb(base+18, VIRTIO_STATUS_ACK | VIRTIO_STATUS_DRV);
        let _features = inl(base+0);
        outl(base+4, 0); // accept no features
        outw(base+14, 0); // queue 0
        let qsz = inw(base+12);
        if qsz == 0 || qsz == 0xFFFF { return Err("VirtIO-blk: no queue"); }
        self.qsz = qsz;
        core::ptr::write_bytes(self.vq_base(), 0, 16384);
        let pfn = (virt_to_phys(self.vq_base() as u64) / 4096) as u32;
        outl(base+8, pfn);
        outb(base+18, VIRTIO_STATUS_ACK | VIRTIO_STATUS_DRV | VIRTIO_STATUS_DRV_OK);
        let cap_lo = inl(base+20) as u64;
        let cap_hi = inl(base+24) as u64;
        self.sectors = cap_lo | (cap_hi<<32);
        self.last_used = 0;
        Ok(())
    }

    unsafe fn do_req(&mut self, write:bool, lba:u64, count:u16) -> Result<(), &'static str> {
        let bytes = count as u32 * 512;
        REQ.0.typ = if write { VIRTIO_BLK_T_OUT } else { VIRTIO_BLK_T_IN };
        REQ.0.reserved = 0; REQ.0.sector = lba;
        STATUS.0[0] = 0xFF;
        let req_phys = virt_to_phys((&raw const REQ.0) as *const _ as u64);
        let buf_phys = virt_to_phys((&raw const DMA_BUF.0) as *const _ as u64);
        let st_phys = virt_to_phys((&raw const STATUS.0) as *const _ as u64);
        *self.desc_ptr(0) = VqDesc{addr:req_phys, len:16, flags:1, next:1};
        *self.desc_ptr(1) = VqDesc{addr:buf_phys, len:bytes, flags:1 | if write {0} else {2}, next:2};
        *self.desc_ptr(2) = VqDesc{addr:st_phys, len:1, flags:2, next:0};
        let idx = core::ptr::read_volatile(self.avail_idx_ptr());
        core::ptr::write_volatile(self.avail_ring_ptr(idx % self.qsz), 0);
        fence(Ordering::SeqCst);
        core::ptr::write_volatile(self.avail_idx_ptr(), idx.wrapping_add(1));
        fence(Ordering::SeqCst);
        outw(self.io_base+16, 0);
        let mut done = false;
        for _ in 0..5_000_000u32 {
            fence(Ordering::SeqCst);
            let used_idx = core::ptr::read_volatile(self.used_idx_ptr());
            if used_idx != self.last_used { self.last_used = used_idx; done=true; break; }
            core::hint::spin_loop();
        }
        if !done { return Err("VirtIO-blk: timeout"); }
        let st = core::ptr::read_volatile(&STATUS.0[0]);
        if st != 0 { return Err("VirtIO-blk: bad status"); }
        Ok(())
    }
}

impl BlockDevice for VirtioBlk {
    fn info(&self) -> BlockDeviceInfo { BlockDeviceInfo { name:"VirtIO-blk", sector_size:512, total_sectors:self.sectors, writable:true } }
    fn read_sectors(&mut self, lba:u64, count:u32, out:&mut [u8]) -> Result<(), &'static str> {
        if !self.ready { return Err("VirtIO-blk: no inicializado"); }
        let mut done=0u32;
        while done < count {
            let chunk = core::cmp::min(count-done, 16) as u16;
            let bytes = chunk as usize * 512;
            unsafe { self.do_req(false, lba+done as u64, chunk)?; out[done as usize*512 .. done as usize*512 + bytes].copy_from_slice(&DMA_BUF.0[..bytes]); }
            done += chunk as u32;
        }
        Ok(())
    }
    fn write_sectors(&mut self, lba:u64, count:u32, data:&[u8]) -> Result<(), &'static str> {
        if !self.ready { return Err("VirtIO-blk: no inicializado"); }
        let mut done=0u32;
        while done < count {
            let chunk = core::cmp::min(count-done, 16) as u16;
            let bytes = chunk as usize * 512;
            unsafe { DMA_BUF.0[..bytes].copy_from_slice(&data[done as usize*512 .. done as usize*512 + bytes]); self.do_req(true, lba+done as u64, chunk)?; }
            done += chunk as u32;
        }
        Ok(())
    }
}
