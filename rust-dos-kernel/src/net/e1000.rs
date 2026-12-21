//! Intel e1000 (82540EM) - driver real mínimo (MMIO + RX/TX DMA polling).
use core::ptr::{read_volatile, write_volatile};

pub const REG_CTRL: u32 = 0x0000;
pub const REG_STATUS: u32 = 0x0008;
pub const REG_EECD: u32 = 0x0010;
pub const REG_EERD: u32 = 0x0014;
pub const REG_ICR: u32 = 0x00C0;
pub const REG_IMS: u32 = 0x00D0;
pub const REG_IMC: u32 = 0x00D8;
pub const REG_RCTL: u32 = 0x0100;
pub const REG_TCTL: u32 = 0x0400;
pub const REG_TIPG: u32 = 0x0410;
pub const REG_RDBAL: u32 = 0x2800;
pub const REG_RDBAH: u32 = 0x2804;
pub const REG_RDLEN: u32 = 0x2808;
pub const REG_RDH: u32 = 0x2810;
pub const REG_RDT: u32 = 0x2818;
pub const REG_TDBAL: u32 = 0x3800;
pub const REG_TDBAH: u32 = 0x3804;
pub const REG_TDLEN: u32 = 0x3808;
pub const REG_TDH: u32 = 0x3810;
pub const REG_TDT: u32 = 0x3818;
pub const REG_RAL0: u32 = 0x5400;
pub const REG_RAH0: u32 = 0x5404;
pub const REG_MTA: u32 = 0x5200;

#[repr(C, align(16))]
#[derive(Clone, Copy, Default)]
pub struct RxDesc { pub addr: u64, pub length: u16, pub checksum: u16, pub status: u8, pub errors: u8, pub special: u16 }
#[repr(C, align(16))]
#[derive(Clone, Copy, Default)]
pub struct TxDesc { pub addr: u64, pub length: u16, pub cso: u8, pub cmd: u8, pub status: u8, pub css: u8, pub special: u16 }

const RX_DESC_N: usize = 32;
const TX_DESC_N: usize = 8;
const BUF_SIZE: usize = 2048;

#[repr(align(4096))]
struct RxRing([RxDesc; RX_DESC_N]);
#[repr(align(4096))]
struct TxRing([TxDesc; TX_DESC_N]);
#[repr(align(4096))]
#[derive(Clone, Copy)]
struct Buf([u8; BUF_SIZE]);

static mut RX_RING: RxRing = RxRing([RxDesc { addr:0,length:0,checksum:0,status:0,errors:0,special:0 }; RX_DESC_N]);
static mut TX_RING: TxRing = TxRing([TxDesc { addr:0,length:0,cso:0,cmd:0,status:0,css:0,special:0 }; TX_DESC_N]);
static mut RX_BUFS: [Buf; RX_DESC_N] = [Buf([0;BUF_SIZE]); RX_DESC_N];
static mut TX_BUFS: [Buf; TX_DESC_N] = [Buf([0;BUF_SIZE]); TX_DESC_N];
static mut RX_CUR: usize = 0;
static mut TX_CUR: usize = 0;

const RXQ_N: usize = 64;
static mut RXQ: [[u8; BUF_SIZE]; RXQ_N] = [[0; BUF_SIZE]; RXQ_N];
static mut RXQ_LEN: [u16; RXQ_N] = [0; RXQ_N];
static mut RXQ_HEAD: usize = 0;
static mut RXQ_TAIL: usize = 0;

pub unsafe fn rxq_push(frame:&[u8], len:usize) {
    let next = (RXQ_TAIL + 1) % RXQ_N;
    if next == RXQ_HEAD { return; } // full
    let n = core::cmp::min(len, BUF_SIZE);
    RXQ[RXQ_TAIL][..n].copy_from_slice(&frame[..n]);
    RXQ_LEN[RXQ_TAIL] = n as u16;
    RXQ_TAIL = next;
}
pub unsafe fn rxq_pop(out:&mut [u8]) -> Option<usize> {
    if RXQ_HEAD == RXQ_TAIL { return None; }
    let n = RXQ_LEN[RXQ_HEAD] as usize;
    let c = core::cmp::min(n, out.len());
    out[..c].copy_from_slice(&RXQ[RXQ_HEAD][..c]);
    RXQ_HEAD = (RXQ_HEAD + 1) % RXQ_N;
    Some(c)
}

pub fn rx_ring_ptr() -> u64 { unsafe { (&raw const RX_RING.0 as *const _ as u64) } }
pub fn rx_buf0_ptr() -> u64 { unsafe { (&raw const RX_BUFS[0].0 as *const _ as u64) } }
pub fn rx_desc0_status() -> u8 { unsafe { core::ptr::read_volatile(&RX_RING.0[0].status) } }

pub unsafe fn virt_to_phys(virt: u64) -> u64 {
    let cr3: u64;
    core::arch::asm!("mov {}, cr3", out(reg) cr3);
    let pml4 = (cr3 & 0x000F_FFFF_FFFF_F000) as *const u64;
    let pml4e = read_volatile(pml4.add(((virt >> 39) & 0x1FF) as usize));
    if pml4e & 1 == 0 { return virt; }
    let pdpt = (pml4e & 0x000F_FFFF_FFFF_F000) as *const u64;
    let pdpte = read_volatile(pdpt.add(((virt >> 30) & 0x1FF) as usize));
    if pdpte & 1 == 0 { return virt; }
    if pdpte & 0x80 != 0 { return (pdpte & 0x000F_FFFF_C000_0000) | (virt & 0x3FFF_FFFF); }
    let pd = (pdpte & 0x000F_FFFF_FFFF_F000) as *const u64;
    let pde = read_volatile(pd.add(((virt >> 21) & 0x1FF) as usize));
    if pde & 1 == 0 { return virt; }
    if pde & 0x80 != 0 { return (pde & 0x000F_FFFF_FFE0_0000) | (virt & 0x1F_FFFF); }
    let pt = (pde & 0x000F_FFFF_FFFF_F000) as *const u64;
    let pte = read_volatile(pt.add(((virt >> 12) & 0x1FF) as usize));
    if pte & 1 == 0 { return virt; }
    (pte & 0x000F_FFFF_FFFF_F000) | (virt & 0xFFF)
}

pub struct E1000 { pub mmio: u64, pub mac: [u8;6], pub ready: bool }

pub static mut E1000_GLOBAL: Option<E1000> = None;
pub unsafe fn set_global(nic: E1000) { E1000_GLOBAL = Some(nic); }
pub unsafe fn global_mut() -> Option<&'static mut E1000> { match &mut E1000_GLOBAL { Some(n) => Some(n), None => None } }

impl super::drivers::NetDevice for E1000 {
    fn name(&self) -> &'static str { "e1000" }
    fn mac(&self) -> [u8;6] { self.mac }
    fn is_ready(&self) -> bool { self.ready }
    fn send(&mut self, frame:&[u8]) -> Result<(), &'static str> { unsafe { E1000::send_frame(self, frame) } }
    fn poll_rx(&mut self, out:&mut [u8]) -> Option<usize> { unsafe { E1000::poll_rx_frame(self, out) } }
}
impl E1000 {
    pub fn new(mmio:u64) -> Self { Self{mmio, mac:[0;6], ready:false} }
    pub unsafe fn read(&self, reg:u32) -> u32 { read_volatile((self.mmio + reg as u64) as *const u32) }
    pub unsafe fn write(&self, reg:u32, val:u32) { write_volatile((self.mmio + reg as u64) as *mut u32, val) }

    pub unsafe fn init(&mut self) -> Result<(), &'static str> {
        // reset
        let ctrl = self.read(REG_CTRL);
        self.write(REG_CTRL, ctrl | (1<<26)); // RST
        for _ in 0..1_000_000 { core::hint::spin_loop(); }
        // disable interrupts for polling mode
        self.write(REG_IMC, 0xFFFF_FFFF);
        let _ = self.read(REG_ICR);

        // MAC from RAL/RAH
        let ral = self.read(REG_RAL0);
        let rah = self.read(REG_RAH0);
        if ral != 0 || (rah & 0xFFFF) != 0 {
            self.mac[0]=(ral & 0xFF) as u8; self.mac[1]=((ral>>8)&0xFF) as u8; self.mac[2]=((ral>>16)&0xFF) as u8; self.mac[3]=((ral>>24)&0xFF) as u8;
            self.mac[4]=(rah & 0xFF) as u8; self.mac[5]=((rah>>8)&0xFF) as u8;
            // ensure AV bit
            self.write(REG_RAH0, rah | (1<<31));
            self.write(REG_RAL0, ral);
        } else {
            // fallback: read EEPROM words 0-2
            for i in 0..3u32 {
                self.write(REG_EERD, 1 | (i << 8));
                let mut val=0u32;
                for _ in 0..100000 { val=self.read(REG_EERD); if val & (1<<4) != 0 { break; } }
                let w = ((val >> 16) & 0xFFFF) as u16;
                self.mac[(i*2) as usize] = (w & 0xFF) as u8;
                self.mac[(i*2+1) as usize] = ((w>>8)&0xFF) as u8;
            }
            // program RAL/RAH
            let ralv = (self.mac[0] as u32) | ((self.mac[1] as u32)<<8) | ((self.mac[2] as u32)<<16) | ((self.mac[3] as u32)<<24);
            let rahv = (self.mac[4] as u32) | ((self.mac[5] as u32)<<8) | (1<<31);
            self.write(REG_RAL0, ralv);
            self.write(REG_RAH0, rahv);
        }

        // clear MTA
        for i in 0..128u32 { self.write(REG_MTA + i*4, 0); }
        // RDTR/RADV
        self.write(0x2820, 0); // RDTR
        self.write(0x282C, 0); // RADV

        // RX ring (use physical addresses)
        for i in 0..RX_DESC_N {
            let buf_virt = (&raw const RX_BUFS[i].0 as *const u8 as u64);
            let buf_phys = virt_to_phys(buf_virt);
            RX_RING.0[i] = RxDesc { addr: buf_phys, length:0, checksum:0, status:0, errors:0, special:0 };
        }
        let rx_addr = virt_to_phys((&raw const RX_RING.0 as *const _ as u64));
        self.write(REG_RDBAL, rx_addr as u32);
        self.write(REG_RDBAH, (rx_addr >> 32) as u32);
        self.write(REG_RDLEN, (RX_DESC_N * core::mem::size_of::<RxDesc>()) as u32);
        self.write(REG_RDH, 0);
        self.write(REG_RDT, (RX_DESC_N as u32) - 1);
        RX_CUR = 0;

        // TX ring (use physical addresses)
        for i in 0..TX_DESC_N {
            let buf_phys = virt_to_phys((&raw const TX_BUFS[i].0 as *const u8 as u64));
            TX_RING.0[i] = TxDesc { addr: buf_phys, length:0, cso:0, cmd:0, status:1, css:0, special:0 };
        }
        let tx_addr = virt_to_phys((&raw const TX_RING.0 as *const _ as u64));
        self.write(REG_TDBAL, tx_addr as u32);
        self.write(REG_TDBAH, (tx_addr >> 32) as u32);
        self.write(REG_TDLEN, (TX_DESC_N * core::mem::size_of::<TxDesc>()) as u32);
        self.write(REG_TDH, 0);
        self.write(REG_TDT, 0);
        TX_CUR = 0;

        // link up
        let ctrl = self.read(REG_CTRL);
        self.write(REG_CTRL, ctrl | (1<<6)); // SLU
        for _ in 0..100000 { core::arch::asm!("pause", options(nomem, nostack, preserves_flags)); }

        // enable RX then arm tail (RDT must be last)
        let rctl = (1<<1) | (1<<3) | (1<<4) | (1<<15) | (1<<26); // EN|UPE|MPE|BAM|SECRC BSIZE 2048
        self.write(REG_RCTL, 0);
        self.write(REG_RDT, (RX_DESC_N as u32) - 1);
        self.write(REG_RCTL, rctl);

        self.write(REG_TCTL, (1<<1) | (1<<3) | (0x10<<4) | (0x40<<12)); // EN, PSP, CT, COLD
        self.write(REG_TIPG, 0x0060200A);
        self.ready = true;
        Ok(())
    }

    pub unsafe fn send_frame(&mut self, frame:&[u8]) -> Result<(), &'static str> {
        if !self.ready { return Err("e1000 not ready"); }
        let idx = TX_CUR % TX_DESC_N;
        let len = core::cmp::min(frame.len(), BUF_SIZE);
        core::ptr::copy_nonoverlapping(frame.as_ptr(), TX_BUFS[idx].0.as_mut_ptr(), len);
        TX_RING.0[idx].addr = virt_to_phys((&raw const TX_BUFS[idx].0 as *const u8 as u64));
        TX_RING.0[idx].length = len as u16;
        TX_RING.0[idx].cmd = (1<<0) | (1<<1) | (1<<3); // EOP IFCS RS
        TX_RING.0[idx].status = 0;
        TX_CUR = (idx + 1) % TX_DESC_N;
        self.write(REG_TDT, TX_CUR as u32);
        // wait DD
        for _ in 0..1_000_000 {
            if read_volatile(&TX_RING.0[idx].status) & 1 != 0 { self.drain_rx(); return Ok(()); }
            core::arch::asm!("pause", options(nomem, nostack, preserves_flags));
        }
        Err("e1000 tx timeout")
    }

    pub unsafe fn drain_rx(&mut self) {
        if !self.ready { return; }
        for _ in 0..RX_DESC_N {
            let idx = RX_CUR % RX_DESC_N;
            core::sync::atomic::fence(core::sync::atomic::Ordering::SeqCst);
            let status = read_volatile(&RX_RING.0[idx].status);
            if status & 1 == 0 { break; }
            let len = read_volatile(&RX_RING.0[idx].length) as usize;
            let n = core::cmp::min(len, BUF_SIZE);
            rxq_push(&RX_BUFS[idx].0[..n], n);
            // recycle
            RX_RING.0[idx].status = 0;
            core::sync::atomic::fence(core::sync::atomic::Ordering::SeqCst);
            let old_tail = RX_CUR;
            RX_CUR = (RX_CUR + 1) % RX_DESC_N;
            self.write(REG_RDT, old_tail as u32);
        }
    }

    pub unsafe fn poll_rx_frame(&mut self, out:&mut [u8]) -> Option<usize> {
        self.drain_rx();
        rxq_pop(out)
    }
}
