//! VirtIO-Net legacy (PCI) - driver mínimo real (rings RX/TX).
#![allow(dead_code)]
use crate::arch::io::{inb, outb, inl, outl, inw, outw};
use crate::net::e1000::virt_to_phys;
use core::ptr::read_volatile;

const VIRTIO_STATUS_ACK: u8 = 1;
const VIRTIO_STATUS_DRIVER: u8 = 2;
const VIRTIO_STATUS_DRIVER_OK: u8 = 4;

#[repr(C)] #[derive(Clone,Copy,Default)] struct VDesc { addr:u64, len:u32, flags:u16, next:u16 }
#[repr(C)] #[derive(Clone,Copy,Default)] struct VUsedElem { id:u32, len:u32 }

// Legacy vring layout for queue size 16: desc(16*16=256) | avail(2+2+16*2+2=38 -> pad to 64) | used aligned to 4096? legacy uses align 4096 page.
// We'll use a single 8192-byte aligned block per queue.
#[repr(align(4096))]
struct Vring([u8; 8192]);
static mut RXQ: Vring = Vring([0;8192]);
static mut TXQ: Vring = Vring([0;8192]);
static mut RX_BUFS: [[u8;2048];16] = [[0;2048];16];
static mut TX_BUFS: [[u8;2048];16] = [[0;2048];16];

const QSZ: u16 = 16;

unsafe fn desc_ptr(q: *mut u8, i: usize) -> *mut VDesc { q.add(i * 16) as *mut VDesc }
unsafe fn avail_ptr(q: *mut u8) -> *mut u16 { q.add(16*QSZ as usize) as *mut u16 } // flags, idx, ring[QSZ], used_event
unsafe fn avail_ring(q:*mut u8, i:usize)->*mut u16 { q.add(16*QSZ as usize + 4 + i*2) as *mut u16 }
unsafe fn used_ptr(q:*mut u8)->*mut u16 {
    // used ring starts at align 4096 within legacy page? For legacy, pfn*4096 points to desc; avail follows; used is aligned to VIRTIO_PCI_VRING_ALIGN (4096).
    // So put used at offset 4096? but our buffer is 8192; easier put desc/avail at 0 and used at 4096.
    q.add(4096) as *mut u16
}
unsafe fn used_ring_id(q:*mut u8, i:usize)->*mut u32 { (q.add(4096 + 4 + i*8)) as *mut u32 }
unsafe fn used_ring_len(q:*mut u8, i:usize)->*mut u32 { (q.add(4096 + 4 + i*8 + 4)) as *mut u32 }
unsafe fn used_idx(q:*mut u8)->*mut u16 { (q.add(4096 + 2)) as *mut u16 }
unsafe fn avail_idx(q:*mut u8)->*mut u16 { (q.add(16*QSZ as usize + 2)) as *mut u16 }

pub struct VirtioNet { pub io: u16, pub mac:[u8;6], pub rx_last:u16, pub tx_last:u16, pub ready:bool }
impl VirtioNet {
    pub unsafe fn new(io:u16)->Self { Self{io, mac:[0;6], rx_last:0, tx_last:0, ready:false} }
    unsafe fn setup_queue(&mut self, qidx:u16, qptr:*mut u8) {
        outw(self.io+0x0E, qidx);
        let size = inw(self.io+0x0C);
        if size==0 { return; }
        // zero queue
        core::ptr::write_bytes(qptr, 0, 8192);
        let pfn = (virt_to_phys(qptr as u64) / 4096) as u32;
        outl(self.io+0x08, pfn);
        let _=size;
    }
    pub unsafe fn init(&mut self) -> Result<(), &'static str> {
        outb(self.io+0x12, 0); // reset
        outb(self.io+0x12, VIRTIO_STATUS_ACK);
        outb(self.io+0x12, VIRTIO_STATUS_ACK | VIRTIO_STATUS_DRIVER);
        let _feat = inl(self.io+0x00);
        outl(self.io+0x04, 0); // accept no fancy features
        for i in 0..6 { self.mac[i] = inb(self.io + 0x14 + i as u16); }
        let rxq = core::ptr::addr_of_mut!(RXQ.0) as *mut u8;
        let txq = core::ptr::addr_of_mut!(TXQ.0) as *mut u8;
        self.setup_queue(0, rxq); // rx
        self.setup_queue(1, txq); // tx
        // post rx buffers
        for i in 0..16usize {
            let d = &mut *desc_ptr(rxq, i);
            d.addr = virt_to_phys(core::ptr::addr_of!(RX_BUFS[i][0]) as u64);
            d.len = 2048;
            d.flags = 2; // WRITE
            d.next = 0;
            *avail_ring(rxq, i) = i as u16;
        }
        core::ptr::write_volatile(avail_idx(rxq), 16);
        outb(self.io+0x12, VIRTIO_STATUS_ACK | VIRTIO_STATUS_DRIVER | VIRTIO_STATUS_DRIVER_OK);
        outw(self.io+0x10, 0); // notify rx
        self.ready = true;
        Ok(())
    }
    pub unsafe fn send_frame(&mut self, frame:&[u8]) -> Result<(), &'static str> {
        if !self.ready { return Err("virtio-net not ready"); }
        let txq = core::ptr::addr_of_mut!(TXQ.0) as *mut u8;
        let idx = (self.tx_last as usize) % 16;
        let len = frame.len().min(1514);
        for b in TX_BUFS[idx][..10].iter_mut() { *b=0; }
        core::ptr::copy_nonoverlapping(frame.as_ptr(), TX_BUFS[idx].as_mut_ptr().add(10), len);
        let d = &mut *desc_ptr(txq, idx);
        d.addr = virt_to_phys(core::ptr::addr_of!(TX_BUFS[idx][0]) as u64);
        d.len = (len+10) as u32;
        d.flags = 0;
        d.next = 0;
        let aidx = read_volatile(avail_idx(txq));
        *avail_ring(txq, (aidx as usize) % 16) = idx as u16;
        core::ptr::write_volatile(avail_idx(txq), aidx.wrapping_add(1));
        outw(self.io+0x10, 1); // notify tx queue
        self.tx_last = self.tx_last.wrapping_add(1);
        Ok(())
    }
    pub unsafe fn poll_rx_frame(&mut self, out:&mut [u8]) -> Option<usize> {
        let rxq = core::ptr::addr_of_mut!(RXQ.0) as *mut u8;
        let used = read_volatile(used_idx(rxq));
        if self.rx_last == used { return None; }
        let slot = (self.rx_last as usize) % 16;
        let id = read_volatile(used_ring_id(rxq, slot)) as usize % 16;
        let len = (read_volatile(used_ring_len(rxq, slot)) as usize).saturating_sub(10);
        let copy_n = core::cmp::min(len, out.len());
        core::ptr::copy_nonoverlapping(RX_BUFS[id].as_ptr().add(10), out.as_mut_ptr(), copy_n);
        // repost
        let aidx = read_volatile(avail_idx(rxq));
        *avail_ring(rxq, (aidx as usize) % 16) = id as u16;
        core::ptr::write_volatile(avail_idx(rxq), aidx.wrapping_add(1));
        self.rx_last = self.rx_last.wrapping_add(1);
        outw(self.io+0x10, 0);
        Some(copy_n)
    }
}
