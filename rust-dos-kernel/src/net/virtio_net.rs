//! VirtIO-Net legacy (PCI) - driver mínimo real (rings RX/TX).
#![allow(dead_code)]
use crate::arch::io::{inb, outb, inl, outl, inw, outw};
use crate::net::e1000::virt_to_phys;
use core::ptr::{read_volatile, write_volatile, write_bytes, copy_nonoverlapping};

const VIRTIO_STATUS_ACK: u8 = 1;
const VIRTIO_STATUS_DRIVER: u8 = 2;
const VIRTIO_STATUS_DRIVER_OK: u8 = 4;
const VIRTIO_F_NOTIFY_ON_EMPTY: u32 = 1 << 24;

#[repr(C)] #[derive(Clone,Copy,Default)] struct VDesc { addr:u64, len:u32, flags:u16, next:u16 }

// Legacy vring layout for queue size N (align 4096):
// desc: 16*N
// avail: 4 + 2*N + 2
// pad to 4096 align
// used: 4 + 8*N + 2
// Soporta qsz hasta 1024 (layout legacy). 32KB por cola.
#[repr(align(4096))]
struct Vring([u8; 32768]);
static mut RXQ: Vring = Vring([0;32768]);
static mut TXQ: Vring = Vring([0;32768]);
static mut RX_BUFS: [[u8;2048]; 32] = [[0;2048];32];
static mut TX_BUFS: [[u8;2048]; 16] = [[0;2048];16];

fn align_up(v: usize, a: usize) -> usize { (v + a - 1) & !(a - 1) }

unsafe fn q_desc(q:*mut u8, i:usize) -> *mut VDesc { q.add(i*16) as *mut VDesc }
unsafe fn q_avail(q:*mut u8, _qsz:usize) -> *mut u8 { q.add(16*_qsz) }
unsafe fn q_avail_flags(q:*mut u8, qsz:usize)->*mut u16 { q_avail(q,qsz) as *mut u16 }
unsafe fn q_avail_idx(q:*mut u8, qsz:usize)->*mut u16 { (q_avail(q,qsz).add(2)) as *mut u16 }
unsafe fn q_avail_ring(q:*mut u8, qsz:usize, i:usize)->*mut u16 { (q_avail(q,qsz).add(4 + i*2)) as *mut u16 }
unsafe fn q_used(q:*mut u8, qsz:usize)->*mut u8 {
    let avail_end = 16*qsz + 4 + 2*qsz + 2;
    q.add(align_up(avail_end, 4096))
}
unsafe fn q_used_flags(q:*mut u8, qsz:usize)->*mut u16 { q_used(q,qsz) as *mut u16 }
unsafe fn q_used_idx(q:*mut u8, qsz:usize)->*mut u16 { (q_used(q,qsz).add(2)) as *mut u16 }
unsafe fn q_used_ring_id(q:*mut u8,qsz:usize,i:usize)->*mut u32 { (q_used(q,qsz).add(4 + i*8)) as *mut u32 }
unsafe fn q_used_ring_len(q:*mut u8,qsz:usize,i:usize)->*mut u32 { (q_used(q,qsz).add(4 + i*8 + 4)) as *mut u32 }

pub struct VirtioNet { pub io: u16, pub mac:[u8;6], pub rx_last:u16, pub tx_last:u16, pub ready:bool, pub qsz:u16 }
impl VirtioNet {
    pub unsafe fn new(io:u16)->Self { Self{io, mac:[0;6], rx_last:0, tx_last:0, ready:false, qsz:0} }

    unsafe fn setup_queue(&mut self, qidx:u16, qptr:*mut u8) -> u16 {
        outw(self.io+0x0E, qidx);
        let size = inw(self.io+0x0C);
        if size==0 { return 0; }
        write_bytes(qptr, 0, 32768);
        let pfn = (virt_to_phys(qptr as u64) / 4096) as u32;
        outl(self.io+0x08, pfn);
        size
    }

    pub unsafe fn init(&mut self) -> Result<(), &'static str> {
        // reset
        outb(self.io+0x12, 0);
        for _ in 0..100000 { core::hint::spin_loop(); }
        outb(self.io+0x12, VIRTIO_STATUS_ACK);
        outb(self.io+0x12, VIRTIO_STATUS_ACK | VIRTIO_STATUS_DRIVER);
        let _feat = inl(self.io+0x00);
        // accept no features (legacy)
        outl(self.io+0x04, 0);
        // read MAC (device-specific config starts at 0x14 for legacy without MSI-X)
        for i in 0..6 { self.mac[i] = inb(self.io + 0x14 + i as u16); }

        let rxq = core::ptr::addr_of_mut!(RXQ.0) as *mut u8;
        let txq = core::ptr::addr_of_mut!(TXQ.0) as *mut u8;
        let rxsz = self.setup_queue(0, rxq);
        let txsz = self.setup_queue(1, txq);
        if rxsz == 0 || txsz == 0 { return Err("virtio-net: queue size 0"); }
        let qsz = core::cmp::min(core::cmp::min(rxsz, txsz) as usize, 1024);
        self.qsz = qsz as u16;

        // post RX buffers (use up to 32 or qsz)
        let n = core::cmp::min(qsz, 32);
        for i in 0..n {
            let d = &mut *q_desc(rxq, i);
            d.addr = virt_to_phys(core::ptr::addr_of!(RX_BUFS[i][0]) as u64);
            d.len = 2048;
            d.flags = 2; // VRING_DESC_F_WRITE
            d.next = 0;
            *q_avail_ring(rxq, qsz, i) = i as u16;
        }
        write_volatile(q_avail_flags(rxq, qsz), 0);
        write_volatile(q_avail_idx(rxq, qsz), n as u16);
        write_volatile(q_used_flags(rxq, qsz), 0);
        // tx avail init
        write_volatile(q_avail_flags(txq, qsz), 0);
        write_volatile(q_avail_idx(txq, qsz), 0);
        write_volatile(q_used_flags(txq, qsz), 0);

        // DRIVER_OK
        outb(self.io+0x12, VIRTIO_STATUS_ACK | VIRTIO_STATUS_DRIVER | VIRTIO_STATUS_DRIVER_OK);
        // notify RX queue
        outw(self.io+0x10, 0);
        // also read ISR to clear
        let _ = inb(self.io+0x13);
        self.ready = true;
        {
            use core::fmt::Write;
            let mut sp = crate::arch::serial::SerialPort::com1();
            let _ = write!(sp, "[NET] VirtIO-Net ready io={:#x} qsz={} mac={:02x}:{:02x}:{:02x}:{:02x}:{:02x}:{:02x}\n",
                self.io, self.qsz, self.mac[0],self.mac[1],self.mac[2],self.mac[3],self.mac[4],self.mac[5]);
        }
        Ok(())
    }

    pub unsafe fn send_frame(&mut self, frame:&[u8]) -> Result<(), &'static str> {
        if !self.ready { return Err("virtio-net not ready"); }
        let txq = core::ptr::addr_of_mut!(TXQ.0) as *mut u8;
        let qsz = self.qsz as usize;
        if qsz == 0 { return Err("virtio-net qsz=0"); }
        let idx = (self.tx_last as usize) % core::cmp::min(qsz, 16);
        let len = frame.len().min(1514);
        // virtio-net header (10 bytes, zeroed = no offloads)
        for b in TX_BUFS[idx][..10].iter_mut() { *b=0; }
        copy_nonoverlapping(frame.as_ptr(), TX_BUFS[idx].as_mut_ptr().add(10), len);
        let d = &mut *q_desc(txq, idx);
        d.addr = virt_to_phys(core::ptr::addr_of!(TX_BUFS[idx][0]) as u64);
        d.len = (len+10) as u32;
        d.flags = 0;
        d.next = 0;
        let aidx = read_volatile(q_avail_idx(txq, qsz));
        let slot = (aidx as usize) % qsz;
        *q_avail_ring(txq, qsz, slot) = idx as u16;
        core::sync::atomic::fence(core::sync::atomic::Ordering::SeqCst);
        write_volatile(q_avail_idx(txq, qsz), aidx.wrapping_add(1));
        core::sync::atomic::fence(core::sync::atomic::Ordering::SeqCst);
        outw(self.io+0x10, 1); // notify tx queue
        self.tx_last = self.tx_last.wrapping_add(1);
        let _ = inb(self.io+0x13); // ack ISR
        Ok(())
    }

    pub unsafe fn poll_rx_frame(&mut self, out:&mut [u8]) -> Option<usize> {
        if !self.ready { return None; }
        let rxq = core::ptr::addr_of_mut!(RXQ.0) as *mut u8;
        let qsz = self.qsz as usize;
        let used = read_volatile(q_used_idx(rxq, qsz));
        if self.rx_last == used { return None; }
        core::sync::atomic::fence(core::sync::atomic::Ordering::SeqCst);
        let slot = (self.rx_last as usize) % qsz;
        let id = read_volatile(q_used_ring_id(rxq, qsz, slot)) as usize;
        let total_len = read_volatile(q_used_ring_len(rxq, qsz, slot)) as usize;
        let frame_len = total_len.saturating_sub(10);
        let copy_n = core::cmp::min(frame_len, out.len());
        if id < 32 {
            copy_nonoverlapping(RX_BUFS[id].as_ptr().add(10), out.as_mut_ptr(), copy_n);
            // repost buffer
            let aidx = read_volatile(q_avail_idx(rxq, qsz));
            let aslot = (aidx as usize) % qsz;
            *q_avail_ring(rxq, qsz, aslot) = id as u16;
            core::sync::atomic::fence(core::sync::atomic::Ordering::SeqCst);
            write_volatile(q_avail_idx(rxq, qsz), aidx.wrapping_add(1));
            core::sync::atomic::fence(core::sync::atomic::Ordering::SeqCst);
            outw(self.io+0x10, 0); // notify rx queue
        }
        self.rx_last = self.rx_last.wrapping_add(1);
        let _ = inb(self.io+0x13);
        Some(copy_n)
    }
}
