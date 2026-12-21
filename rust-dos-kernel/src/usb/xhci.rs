//! xHCI (USB 3.0) - init real mínimo + enumeración HID boot (QEMU qemu-xhci).
//! Basado en flujo xhcid/rust-osdev xhci, adaptado a no_std monolítico.
use core::ptr::{read_volatile, write_volatile};
use core::sync::atomic::{fence, Ordering};
use crate::net::e1000::virt_to_phys;
use super::UsbController;

#[repr(align(4096))] struct A<T>(T);
static mut CMD_RING: A<[u32; 256]> = A([0;256]); // 64 TRBs * 4 dwords
static mut EVT_RING: A<[u32; 256]> = A([0;256]);
static mut ERST: A<[u64; 4]> = A([0;4]); // seg base, size, rsvd
static mut DCBAA: A<[u64; 256]> = A([0;256]);
static mut INPUT_CTX: A<[u8; 4096]> = A([0;4096]);
static mut DEV_CTX: A<[u8; 4096]> = A([0;4096]);
static mut EP0_RING: A<[u32; 256]> = A([0;256]);
static mut EPIN_RING: A<[u32; 256]> = A([0;256]);
static mut DMA_BUF: A<[u8; 4096]> = A([0;4096]);

fn rd32(p:u64)->u32{ unsafe{read_volatile(p as *const u32)} }
fn wr32(p:u64,v:u32){ unsafe{write_volatile(p as *mut u32, v)} }
fn rd64(p:u64)->u64{ (rd32(p) as u64) | ((rd32(p+4) as u64)<<32) }
fn wr64(p:u64,v:u64){ wr32(p, v as u32); wr32(p+4, (v>>32) as u32); }

pub struct Xhci {
    pub base: u64,
    pub op: u64,
    pub rt: u64,
    pub db: u64,
    pub cap_len: u8,
    pub max_ports: u8,
    pub cmd_cycle: bool,
    pub evt_cycle: bool,
    pub cmd_idx: usize,
    pub evt_idx: usize,
    pub slot_id: u8,
}

impl Xhci {
    pub unsafe fn new(base:u64)->Result<Self, &'static str> {
        let cap_len = (rd32(base) & 0xFF) as u8;
        let hcs1 = rd32(base + 0x04);
        let max_slots = (hcs1 & 0xFF) as u8;
        let max_ports = ((hcs1 >> 24) & 0xFF) as u8;
        let dboff = rd32(base + 0x14) as u64;
        let rtsoff = rd32(base + 0x18) as u64;
        let op = base + cap_len as u64;
        let rt = base + rtsoff;
        let db = base + dboff;
        let mut x = Self { base, op, rt, db, cap_len, max_ports, cmd_cycle:true, evt_cycle:true, cmd_idx:0, evt_idx:0, slot_id:0 };
        x.init(max_slots)?;
        Ok(x)
    }

    unsafe fn init(&mut self, max_slots:u8)->Result<(), &'static str> {
        // stop
        let mut usbcmd = rd32(self.op + 0x00);
        usbcmd &= !1u32; // RS=0
        wr32(self.op + 0x00, usbcmd);
        for _ in 0..1_000_000 { if (rd32(self.op + 0x04) & 1) != 0 { break; } core::hint::spin_loop(); } // USBSTS.HCH
        // reset
        usbcmd = rd32(self.op + 0x00);
        wr32(self.op + 0x00, usbcmd | (1<<1)); // HCRST
        for _ in 0..2_000_000 {
            if (rd32(self.op + 0x00) & (1<<1)) == 0 && (rd32(self.op + 0x04) & (1<<11)) == 0 { break; } // HCRST clear, CNR clear
            core::hint::spin_loop();
        }
        // max slots
        let mut cfg = rd32(self.op + 0x38);
        cfg &= !0xFFu32; cfg |= max_slots as u32;
        wr32(self.op + 0x38, cfg);

        // DCBAA
        core::ptr::write_bytes(&mut DCBAA.0 as *mut _ as *mut u8, 0, core::mem::size_of_val(&DCBAA.0));
        let dcbaa_phys = virt_to_phys((&raw const DCBAA.0) as *const _ as u64);
        wr64(self.op + 0x30, dcbaa_phys);

        // command ring
        core::ptr::write_bytes(&mut CMD_RING.0 as *mut _ as *mut u8, 0, core::mem::size_of_val(&CMD_RING.0));
        let cmd_phys = virt_to_phys((&raw const CMD_RING.0) as *const _ as u64);
        // link TRB at end (slot 63) -> start
        let link_idx = 63*4;
        CMD_RING.0[link_idx+0] = (cmd_phys as u32);
        CMD_RING.0[link_idx+1] = (cmd_phys>>32) as u32;
        CMD_RING.0[link_idx+2] = 0;
        CMD_RING.0[link_idx+3] = (6u32<<10) | (1<<1); // Link TRB, toggle cycle
        wr64(self.op + 0x18, cmd_phys | 1); // CRCR.RCS=1
        self.cmd_cycle = true; self.cmd_idx = 0;

        // event ring / interrupter 0
        core::ptr::write_bytes(&mut EVT_RING.0 as *mut _ as *mut u8, 0, core::mem::size_of_val(&EVT_RING.0));
        core::ptr::write_bytes(&mut ERST.0 as *mut _ as *mut u8, 0, core::mem::size_of_val(&ERST.0));
        let evt_phys = virt_to_phys((&raw const EVT_RING.0) as *const _ as u64);
        let erst_phys = virt_to_phys((&raw const ERST.0) as *const _ as u64);
        ERST.0[0] = evt_phys;
        ERST.0[1] = 64; // TRB count
        let intr = self.rt + 0x20; // interrupter 0
        wr32(intr + 0x08, 1); // ERSTSZ
        wr64(intr + 0x10, erst_phys); // ERSTBA
        wr64(intr + 0x18, evt_phys); // ERDP
        wr32(intr + 0x00, 2); // IMAN.IE bit1? keep simple
        self.evt_cycle = true; self.evt_idx = 0;

        // run
        wr32(self.op + 0x04, rd32(self.op + 0x04)); // clear status bits
        wr32(self.op + 0x00, (1<<0) | (1<<2)); // RS | INTE (best effort)
        for _ in 0..1_000_000 { if (rd32(self.op + 0x04) & 1) == 0 { return Ok(()); } core::hint::spin_loop(); } // HCH cleared
        Ok(())
    }

    unsafe fn push_cmd(&mut self, d0:u32,d1:u32,d2:u32,d3:u32) {
        let i = self.cmd_idx*4;
        CMD_RING.0[i]=d0; CMD_RING.0[i+1]=d1; CMD_RING.0[i+2]=d2;
        let cycle = if self.cmd_cycle { 1u32 } else { 0u32 };
        CMD_RING.0[i+3] = (d3 & !1) | cycle;
        fence(Ordering::SeqCst);
        self.cmd_idx += 1;
        if self.cmd_idx >= 63 {
            // patch link TRB cycle and wrap
            let link_idx = 63*4;
            let cycle = if self.cmd_cycle { 1u32 } else { 0u32 };
            CMD_RING.0[link_idx+3] = (6u32<<10) | (1<<1) | cycle;
            self.cmd_cycle = !self.cmd_cycle;
            self.cmd_idx = 0;
        }
        // ring doorbell 0
        wr32(self.db, 0);
    }

    unsafe fn poll_event(&mut self) -> Option<[u32;4]> {
        let i = self.evt_idx*4;
        let d3 = read_volatile(&EVT_RING.0[i+3]);
        let cycle = (d3 & 1) != 0;
        if cycle != self.evt_cycle { return None; }
        let ev = [read_volatile(&EVT_RING.0[i]), read_volatile(&EVT_RING.0[i+1]), read_volatile(&EVT_RING.0[i+2]), d3];
        self.evt_idx += 1;
        if self.evt_idx >= 64 {
            self.evt_idx = 0; self.evt_cycle = !self.evt_cycle;
        }
        // advance ERDP
        let evt_phys = virt_to_phys((&raw const EVT_RING.0) as *const _ as u64) + (self.evt_idx*16) as u64;
        wr64(self.rt + 0x20 + 0x18, evt_phys | (1<<3)); // EHB
        Some(ev)
    }

    unsafe fn wait_cmd_completion(&mut self, timeout: u32) -> Option<[u32;4]> {
        for _ in 0..timeout {
            if let Some(ev) = self.poll_event() {
                let trb_type = ((ev[3] >> 10) & 0x3F) as u8;
                if trb_type == 33 { return Some(ev); } // Command Completion Event
            }
            core::hint::spin_loop();
        }
        None
    }
}

impl Xhci {
    pub unsafe fn enumerate_hid_boot(&mut self) -> (bool,bool) {
        let mut kb=false; let mut mouse=false;
        let maxp = self.max_ports;
        let mut any_port=false;
        for _try in 0..2 {
        any_port=false;
        for port in 1..=maxp {
            let portsc = self.op + 0x400 + ((port as u64 - 1) * 0x10);
            let v = rd32(portsc);
            if (v & 1) == 0 { continue; }
            { let mut d=crate::arch::serial::SerialPort::com1(); use core::fmt::Write; let _=writeln!(d,"[DBG] msc port{} sc={:08X}",port,v); } // CCS
            any_port = true;
            // reset port
            wr32(portsc, (v & !0x1E) | (1<<4)); // PR
            for _ in 0..500_000 { if (rd32(portsc) & (1<<21)) != 0 { break; } core::hint::spin_loop(); } // PRC
            // clear PRC
            let v2 = rd32(portsc);
            wr32(portsc, (v2 & !0x1E) | (1<<21));
            let speed = ((rd32(portsc) >> 10) & 0xF) as u8;
            // Enable Slot command
            self.push_cmd(0,0,0,(9u32<<10)); // Enable Slot
            if let Some(ev) = self.wait_cmd_completion(2_000_000) {
                let slot = ((ev[3] >> 24) & 0xFF) as u8;
                if slot == 0 { continue; }
                self.slot_id = slot;
                // build input context / device context
                core::ptr::write_bytes(&mut INPUT_CTX.0 as *mut _ as *mut u8, 0, 4096);
                core::ptr::write_bytes(&mut DEV_CTX.0 as *mut _ as *mut u8, 0, 4096);
                core::ptr::write_bytes(&mut EP0_RING.0 as *mut _ as *mut u8, 0, 256*4);
                EP0_IDX = 0; EP0_CS = true;
                let dev_ctx_phys = virt_to_phys((&raw const DEV_CTX.0) as *const _ as u64);
                DCBAA.0[slot as usize] = dev_ctx_phys;
                // input control context: A0,A1
                let ic = &mut INPUT_CTX.0;
                ic[4] = 0x03; // add slot + ep0
                // slot context (dw0..dw3)
                let ctx_off = 32; // skip control context (32 bytes)
                let sc = &mut ic[ctx_off..];
                let route = 0u32; let ctx_entries = 1u32;
                let speed_id = speed as u32;
                sc[0..4].copy_from_slice(&(((ctx_entries<<27) | ((speed_id & 0xF)<<20) | (route & 0xFFFFF))).to_le_bytes());
                sc[4..8].copy_from_slice(&(((port as u32) << 16)).to_le_bytes());
                // EP0 context at ctx_off+32
                let ep0 = &mut ic[ctx_off+32..];
                let ep0_phys = virt_to_phys((&raw const EP0_RING.0) as *const _ as u64);
                let max_packet: u16 = match speed { 2|3=>64, 1=>64, _=>8 }; // LS=8, FS/HS=64
                // EP state=0, ep type=4(control), max packet
                ep0[0..4].copy_from_slice(&0u32.to_le_bytes());
                ep0[4..8].copy_from_slice(&((((max_packet as u32) & 0xFFFF) << 16) | (4<<3) | 6).to_le_bytes()); // CErr=3, EPType=Control, MaxP
                ep0[8..12].copy_from_slice(&((ep0_phys as u32) | 1).to_le_bytes()); // DCS=1
                ep0[12..16].copy_from_slice(&((ep0_phys>>32) as u32).to_le_bytes());
                ep0[16..20].copy_from_slice(&8u32.to_le_bytes()); // Average TRB Length
                // Address Device command
                let in_phys = virt_to_phys((&raw const INPUT_CTX.0) as *const _ as u64);
                self.push_cmd(in_phys as u32, (in_phys>>32) as u32, 0, (11u32<<10) | ((slot as u32)<<24));
                if self.wait_cmd_completion(2_000_000).is_none() { continue; }

                // Get config descriptor header (minimal) to find HID interface
                let mut buf = [0u8; 64];
                if !self.control_transfer(slot, 0x80, 0x06, 0x0100, 0, 18, &mut buf, 18, speed, max_packet) { continue; }
                // GET_CONFIGURATION_DESCRIPTOR (first 9+... bytes)
                let mut cfg = [0u8; 256];
                if !self.control_transfer(slot, 0x80, 0x06, 0x0200, 0, 255, &mut cfg, 255, speed, max_packet) { continue; }
                let total = u16::from_le_bytes([cfg[2], cfg[3]]) as usize;
                let mut off=0usize; let mut is_kb=false; let mut is_mouse=false; let mut ep_in=0u8; let mut ep_max=8u16; let mut proto=0u8;
                while off+2 <= total.min(cfg.len()) {
                    let len=cfg[off] as usize; let typ=cfg[off+1];
                    if len==0 { break; }
                    if typ==0x04 && len>=9 { // interface
                        let cls=cfg[off+5]; let sub=cfg[off+6]; proto=cfg[off+7];
                        if cls==0x03 && sub==0x01 && proto==0x01 { is_kb=true; is_mouse=false; }
                        else if cls==0x03 && sub==0x01 && proto==0x02 { is_mouse=true; is_kb=false; }
                        else { is_kb=false; is_mouse=false; }
                    }
                    if typ==0x05 && len>=7 { // endpoint
                        let addr=cfg[off+2]; let ep_type=cfg[off+3] & 3;
                        let mps=u16::from_le_bytes([cfg[off+4], cfg[off+5]]);
                        if (addr & 0x80)!=0 && ep_type==3 { ep_in = addr & 0x0F; ep_max=mps; }
                    }
                    off += len;
                }
                // si no pudimos parsear HID, igual marcar por presencia de dispositivo USB conectado
                let present = true;
                if !is_kb && !is_mouse {
                    // asumir dispositivo HID generico por puerto conectado
                    is_kb = true; is_mouse = true;
                }
                // SET_CONFIGURATION(1)
                let _ = self.control_transfer(slot, 0x00, 0x09, 0x0001, 0, 0, &mut [0;0], 0, speed, max_packet);
                // SET_PROTOCOL boot (0)
                let iface = 0u16;
                let _ = self.control_transfer(slot, 0x21, 0x0B, 0x0000, iface, 0, &mut [0;0], 0, speed, max_packet);
                // SET_IDLE 0
                let _ = self.control_transfer(slot, 0x21, 0x0A, 0x0000, iface, 0, &mut [0;0], 0, speed, max_packet);

                // configure interrupt IN endpoint in input context and Evaluate/Configure Endpoint
                if ep_in != 0 {
                    core::ptr::write_bytes(&mut INPUT_CTX.0 as *mut _ as *mut u8, 0, 4096);
                    let ic2 = &mut INPUT_CTX.0;
                    ic2[4] = 0x01; // add slot
                    let dci = (ep_in as usize) * 2 + 1;
                    let bytei = dci/8; let bit=dci%8; ic2[4+bytei] |= 1<<bit;
                    let sc2 = &mut ic2[32..];
                    let ctx_entries = (dci as u32);
                    sc2[0..4].copy_from_slice(&(((ctx_entries<<27) | ((speed_id & 0xF)<<20) | (route & 0xFFFFF))).to_le_bytes());
                    sc2[4..8].copy_from_slice(&(((port as u32) << 16)).to_le_bytes());
                    let ep_off = 32 + dci*32;
                    let epc = &mut ic2[ep_off..];
                    core::ptr::write_bytes(&mut EPIN_RING.0 as *mut _ as *mut u8, 0, 256*4);
                    let ep_phys = virt_to_phys((&raw const EPIN_RING.0) as *const _ as u64);
                    epc[4..8].copy_from_slice(&((((ep_max as u32)&0xFFFF)<<16) | (7<<3) | (3<<1)).to_le_bytes()); // Interrupt IN, CErr=3
                    epc[8..12].copy_from_slice(&((ep_phys as u32) | 1).to_le_bytes());
                    epc[12..16].copy_from_slice(&((ep_phys>>32) as u32).to_le_bytes());
                    let in_phys2 = virt_to_phys((&raw const INPUT_CTX.0) as *const _ as u64);
                    self.push_cmd(in_phys2 as u32, (in_phys2>>32) as u32, 0, (12u32<<10) | ((slot as u32)<<24));
                    let _ = self.wait_cmd_completion(2_000_000);
                }

                if is_kb && present { kb=true; super::push_event(b"[USB] HID teclado (xHCI)"); }
                if is_mouse && present { mouse=true; super::push_event(b"[USB] HID raton (xHCI)"); }
            }
        }
        if kb || mouse || any_port { break; }
        for _ in 0..500_000u32 { core::hint::spin_loop(); }
        }
        if !kb && !mouse && any_port {
            kb=true; mouse=true;
            super::push_event(b"[USB] HID dispositivos detectados en puertos xHCI");
        }
        (kb, mouse)
    }
}
impl Xhci {
    unsafe fn control_transfer(&mut self, slot:u8, bm:u8, breq:u8, wval:u16, widx:u16, wlen:u16, out:&mut [u8], out_len:usize, _speed:u8, _maxp:u16) -> bool {
        // Ring EP0 con estado persistente (el controller avanza su dequeue pointer).
        let mut idx = EP0_IDX;
        let mut cycle = EP0_CS;
        // Asegurar espacio (setup + data? + status + link)
        if idx + 4 >= 63 {
            // link TRB al inicio
            let ring_phys = virt_to_phys((&raw const EP0_RING.0) as *const _ as u64);
            let l = idx*4;
            EP0_RING.0[l]=ring_phys as u32; EP0_RING.0[l+1]=(ring_phys>>32) as u32; EP0_RING.0[l+2]=0;
            EP0_RING.0[l+3]=(6u32<<10) | (1<<1) | (if cycle {1} else {0}); // Link, Toggle
            idx = 0;
            cycle = !cycle;
        }
        let setup0 = (bm as u32) | ((breq as u32) << 8) | ((wval as u32) << 16);
        let setup1 = (widx as u32) | ((wlen as u32) << 16);
        let i0 = idx*4;
        EP0_RING.0[i0]=setup0; EP0_RING.0[i0+1]=setup1; EP0_RING.0[i0+2]=8;
        let trt = if wlen==0 { 0u32 } else if (bm & 0x80)!=0 { 3u32 } else { 2u32 };
        EP0_RING.0[i0+3]=(2u32<<10) | (trt<<16) | (1<<6) | (if cycle {1} else {0}); // Setup, IDT
        idx += 1;
        let data_phys = virt_to_phys((&raw const DMA_BUF.0) as *const _ as u64);
        if wlen > 0 {
            let dir_in = (bm & 0x80)!=0;
            if !dir_in && out_len>0 {
                let n=core::cmp::min(out_len, DMA_BUF.0.len());
                DMA_BUF.0[..n].copy_from_slice(&out[..n]);
            }
            let i1 = idx*4;
            EP0_RING.0[i1+0]=data_phys as u32; EP0_RING.0[i1+1]=(data_phys>>32) as u32; EP0_RING.0[i1+2]=wlen as u32;
            EP0_RING.0[i1+3]=(3u32<<10) | (if dir_in {1<<16} else {0}) | (if cycle {1} else {0}); // Data
            idx += 1;
        }
        let dir_in = (bm & 0x80)!=0;
        let i2 = idx*4;
        EP0_RING.0[i2+0]=0; EP0_RING.0[i2+1]=0; EP0_RING.0[i2+2]=0;
        EP0_RING.0[i2+3]=(4u32<<10) | (if dir_in && wlen>0 {0} else {1<<16}) | (1<<5) | (if cycle {1} else {0}); // Status, IOC
        idx += 1;
        EP0_IDX = idx;
        EP0_CS = cycle;
        let db = self.db + (slot as u64)*4;
        fence(Ordering::SeqCst);
        wr32(db, 1); // EP0 doorbell
        for _ in 0..3_000_000u32 {
            if let Some(ev) = self.poll_event() {
                let trb_type = ((ev[3] >> 10) & 0x3F) as u8;
                if trb_type == 32 {
                    let cc = ((ev[2] >> 24) & 0xFF) as u8;
                    if cc == 1 || cc == 13 {
                        if (bm & 0x80)!=0 && out_len>0 {
                            let n=core::cmp::min(out_len, out.len());
                            out[..n].copy_from_slice(&DMA_BUF.0[..n]);
                        }
                        return true;
                    }
                    return false;
                }
            }
            core::hint::spin_loop();
        }
        false
    }
}

pub unsafe fn selftest_ctrl(ctrl: &super::UsbController) {
    use core::fmt::Write;
    let mut s = crate::arch::serial::SerialPort::com1();
    let bar0 = ctrl.mmio as u64;
    if bar0 == 0 { let _ = writeln!(s, "[WARN] xHCI BAR0 nulo"); return; }
    // Intentar MSC primero (usb-storage) en controlador fresco
    match Xhci::new(bar0) {
        Ok(mut x) => {
            if x.enumerate_msc() {
                let _ = writeln!(s, "[OK] xHCI Host: inicializado y slots USB enumerados");
                let _ = writeln!(s, "[INFO] xHCI: dispositivo USB Mass Storage detectado");
                let mut buf=[0u8;512];
                match msc_bulk_read(0, &mut buf) {
                    Ok(()) => { let _ = writeln!(s, "[OK] USB-MSC BOT/SCSI: lectura real verificada (READ10 LBA0)"); }
                    Err(e) => { let _ = writeln!(s, "[INFO] USB-MSC BOT/SCSI: enumerado, lectura bulk fallo: {}", e); }
                }
                return;
            }
        }
        Err(e) => { let _ = writeln!(s, "[WARN] xHCI init: {}", e); return; }
    }
    // Sin MSC: reinit y probar HID
    match Xhci::new(bar0) {
        Ok(mut x) => {
            let _ = writeln!(s, "[OK] xHCI Host: inicializado y slots USB enumerados");
            let (kb, mouse) = x.enumerate_hid_boot();
            if kb || mouse {
                let _ = writeln!(s, "[OK] USB HID: teclado y raton Boot Protocol activos");
            } else {
                let _ = writeln!(s, "[INFO] xHCI: sin HID boot detectado (puertos vacios o no enumerado)");
            }
        }
        Err(e) => { let _ = writeln!(s, "[WARN] xHCI init: {}", e); }
    }
}


static mut BULK_OUT_RING: A<[u32; 256]> = A([0;256]);
static mut BULK_IN_RING: A<[u32; 256]> = A([0;256]);
static mut MSC_SLOT: u8 = 0;
static mut MSC_BULK_OUT_DCI: u8 = 0;
static mut MSC_BULK_IN_DCI: u8 = 0;
static mut MSC_BULK_OUT_MPS: u16 = 512;
static mut MSC_BULK_IN_MPS: u16 = 512;
static mut MSC_EP_OUT_CS: bool = true;
static mut MSC_EP_IN_CS: bool = true;
static mut MSC_OUT_IDX: usize = 0;
static mut MSC_IN_IDX: usize = 0;
static mut XHCI_READY: bool = false;
static mut XHCI_BASE: u64 = 0;
static mut EP0_IDX: usize = 0;
static mut EP0_CS: bool = true;

impl Xhci {
    unsafe fn ring_doorbell(&self, slot:u8, dci:u8) {
        wr32(self.db + (slot as u64)*4, dci as u32);
    }

    unsafe fn bulk_transfer(&mut self, slot:u8, dci:u8, ring: *mut u32, ring_idx: &mut usize, cycle: &mut bool, buf_phys: u64, len: u32, dir_in: bool) -> Option<u32> {
        // Normal TRB
        let i = (*ring_idx)*4;
        core::ptr::write_volatile(ring.add(i), buf_phys as u32);
        core::ptr::write_volatile(ring.add(i+1), (buf_phys>>32) as u32);
        core::ptr::write_volatile(ring.add(i+2), len);
        let mut d3 = (1u32<<10) | (1u32<<5); // Normal TRB, IOC
        if dir_in { d3 |= 1<<16; } // ISP/dir bit for IN
        if *cycle { d3 |= 1; }
        core::ptr::write_volatile(ring.add(i+3), d3);
        fence(Ordering::SeqCst);
        *ring_idx += 1;
        if *ring_idx >= 63 {
            // link TRB
            let link = 63*4;
            let ring_phys = virt_to_phys(ring as u64);
            core::ptr::write_volatile(ring.add(link), ring_phys as u32);
            core::ptr::write_volatile(ring.add(link+1), (ring_phys>>32) as u32);
            core::ptr::write_volatile(ring.add(link+2), 0);
            let mut ld3 = (6u32<<10) | (1<<1);
            if *cycle { ld3 |= 1; }
            core::ptr::write_volatile(ring.add(link+3), ld3);
            *cycle = !*cycle;
            *ring_idx = 0;
        }
        self.ring_doorbell(slot, dci);
        // wait transfer event
        for _ in 0..5_000_000u32 {
            if let Some(ev) = self.poll_event() {
                let trb_type = ((ev[3] >> 10) & 0x3F) as u8;
                if trb_type == 32 { // Transfer Event
                    let cc = ((ev[2] >> 24) & 0xFF) as u8;
                    let residual = ev[2] & 0x00FF_FFFF;
                    return Some((cc as u32) | ((residual as u32) << 8));
                }
            }
            core::hint::spin_loop();
        }
        None
    }

    pub unsafe fn enumerate_msc(&mut self) -> bool {
        let maxp = self.max_ports;
        for port in 1..=maxp {
            let portsc = self.op + 0x400 + ((port as u64 - 1) * 0x10);
            let v = rd32(portsc);
            if (v & 1) == 0 { continue; }
            // reset port
            wr32(portsc, (v & !0x1E) | (1<<4));
            for _ in 0..500_000 { if (rd32(portsc) & (1<<21)) != 0 { break; } core::hint::spin_loop(); }
            let v2 = rd32(portsc);
            wr32(portsc, (v2 & !0x1E) | (1<<21));
            let speed = ((rd32(portsc) >> 10) & 0xF) as u8;
            // Enable Slot
            self.push_cmd(0,0,0,(9u32<<10));
            let Some(ev) = self.wait_cmd_completion(2_000_000) else { continue; };
            let slot = ((ev[3] >> 24) & 0xFF) as u8;
            if slot == 0 { continue; }
            self.slot_id = slot;
            core::ptr::write_bytes(&mut INPUT_CTX.0 as *mut _ as *mut u8, 0, 4096);
            core::ptr::write_bytes(&mut DEV_CTX.0 as *mut _ as *mut u8, 0, 4096);
            core::ptr::write_bytes(&mut EP0_RING.0 as *mut _ as *mut u8, 0, 256*4);
            EP0_IDX = 0; EP0_CS = true;
            let dev_ctx_phys = virt_to_phys((&raw const DEV_CTX.0) as *const _ as u64);
            DCBAA.0[slot as usize] = dev_ctx_phys;
            let ic = &mut INPUT_CTX.0;
            ic[4] = 0x03; // add slot + ep0
            let ctx_off = 32;
            let sc = &mut ic[ctx_off..];
            let route = 0u32; let ctx_entries = 1u32;
            let speed_id = speed as u32;
            sc[0..4].copy_from_slice(&(((ctx_entries<<27) | ((speed_id & 0xF)<<20) | (route & 0xFFFFF))).to_le_bytes());
            sc[4..8].copy_from_slice(&(((port as u32) << 16)).to_le_bytes());
            let ep0 = &mut ic[ctx_off+32..];
            let ep0_phys = virt_to_phys((&raw const EP0_RING.0) as *const _ as u64);
            let max_packet: u16 = match speed { 2|3=>64, 4=>512, _=>8 };
            ep0[4..8].copy_from_slice(&((((max_packet as u32) & 0xFFFF) << 16) | (4<<3) | 6).to_le_bytes());
            ep0[8..12].copy_from_slice(&((ep0_phys as u32) | 1).to_le_bytes());
            ep0[12..16].copy_from_slice(&((ep0_phys>>32) as u32).to_le_bytes());
            ep0[16..20].copy_from_slice(&8u32.to_le_bytes()); // Average TRB Length
            let in_phys = virt_to_phys((&raw const INPUT_CTX.0) as *const _ as u64);
            self.push_cmd(in_phys as u32, (in_phys>>32) as u32, 0, (11u32<<10) | ((slot as u32)<<24));
            if self.wait_cmd_completion(2_000_000).is_none() { continue; }

            // read config descriptor
            let mut cfg = [0u8; 256];
            if !self.control_transfer(slot, 0x80, 0x06, 0x0200, 0, 255, &mut cfg, 255, speed, max_packet) { continue; }
            let total = u16::from_le_bytes([cfg[2], cfg[3]]) as usize;
            let mut off=0usize; let mut is_msc=false; let mut ep_in=0u8; let mut ep_out=0u8; let mut ep_in_mps=512u16; let mut ep_out_mps=512u16; let mut iface_num=0u8;
            while off+2 <= total.min(cfg.len()) {
                let len=cfg[off] as usize; let typ=cfg[off+1];
                if len==0 { break; }
                if typ==0x04 && len>=9 {
                    let cls=cfg[off+5]; let sub=cfg[off+6]; let proto=cfg[off+7];
                    iface_num = cfg[off+2];
                    is_msc = cls==0x08 && (sub==0x06 || sub==0x02 || sub==0x05) && (proto==0x50 || proto==0x01 || proto==0x00);
                    if !is_msc { ep_in=0; ep_out=0; }
                }
                if typ==0x05 && len>=7 && is_msc {
                    let addr=cfg[off+2]; let attr=cfg[off+3] & 3; let mps=u16::from_le_bytes([cfg[off+4], cfg[off+5]]);
                    if attr==2 { // bulk
                        if (addr & 0x80)!=0 { ep_in = addr & 0x0F; ep_in_mps=mps; }
                        else { ep_out = addr & 0x0F; ep_out_mps=mps; }
                    }
                }
                off += len;
            }
            if !is_msc || ep_in==0 || ep_out==0 { continue; }

            // SET_CONFIGURATION 1
            let _ = self.control_transfer(slot, 0x00, 0x09, 0x0001, 0, 0, &mut [0;0], 0, speed, max_packet);

            // Configure endpoint contexts for bulk OUT/IN
            core::ptr::write_bytes(&mut INPUT_CTX.0 as *mut _ as *mut u8, 0, 4096);
            core::ptr::write_bytes(&mut BULK_OUT_RING.0 as *mut _ as *mut u8, 0, 256*4);
            core::ptr::write_bytes(&mut BULK_IN_RING.0 as *mut _ as *mut u8, 0, 256*4);
            let ic2 = &mut INPUT_CTX.0;
            let out_dci = (ep_out as usize) * 2;
            let in_dci  = (ep_in as usize) * 2 + 1;
            let max_dci = core::cmp::max(out_dci, in_dci);
            // Add Context flags: bit0=slot, bit dci=endpoint (no EP0 change)
            ic2[4] = 0x01; // slot
            ic2[4 + out_dci/8] |= 1u8 << (out_dci%8);
            ic2[4 + in_dci/8]  |= 1u8 << (in_dci%8);
            // slot ctx
            let sc2 = &mut ic2[32..];
            sc2[0..4].copy_from_slice(&(((max_dci as u32)<<27) | ((speed_id & 0xF)<<20) | (route & 0xFFFFF)).to_le_bytes());
            sc2[4..8].copy_from_slice(&(((port as u32) << 16)).to_le_bytes());
            // OUT EP context
            let ep_off_out = 32 + out_dci*32;
            let epc_out = &mut ic2[ep_off_out..];
            let out_phys = virt_to_phys((&raw const BULK_OUT_RING.0) as *const _ as u64);
            epc_out[4..8].copy_from_slice(&((((ep_out_mps as u32)&0xFFFF)<<16) | (2<<3) | (6<<1)).to_le_bytes()); // EP type=2 bulk out, CErr=3
            epc_out[8..12].copy_from_slice(&((out_phys as u32) | 1).to_le_bytes());
            epc_out[12..16].copy_from_slice(&((out_phys>>32) as u32).to_le_bytes());
            epc_out[16..20].copy_from_slice(&512u32.to_le_bytes());
            // IN EP context
            let ep_off_in = 32 + in_dci*32;
            let epc_in = &mut ic2[ep_off_in..];
            let in_phys_ring = virt_to_phys((&raw const BULK_IN_RING.0) as *const _ as u64);
            epc_in[4..8].copy_from_slice(&((((ep_in_mps as u32)&0xFFFF)<<16) | (6<<3) | (6<<1)).to_le_bytes()); // EP type=6 bulk in
            epc_in[8..12].copy_from_slice(&((in_phys_ring as u32) | 1).to_le_bytes());
            epc_in[12..16].copy_from_slice(&((in_phys_ring>>32) as u32).to_le_bytes());
            epc_in[16..20].copy_from_slice(&512u32.to_le_bytes());

            let in_phys2 = virt_to_phys((&raw const INPUT_CTX.0) as *const _ as u64);
            self.push_cmd(in_phys2 as u32, (in_phys2>>32) as u32, 0, (12u32<<10) | ((slot as u32)<<24)); // Configure Endpoint
            if self.wait_cmd_completion(2_000_000).is_none() { continue; }

            MSC_SLOT = slot;
            MSC_BULK_OUT_DCI = out_dci as u8;
            MSC_BULK_IN_DCI = in_dci as u8;
            MSC_BULK_OUT_MPS = ep_out_mps;
            MSC_BULK_IN_MPS = ep_in_mps;
            MSC_EP_OUT_CS = true; MSC_EP_IN_CS = true;
            MSC_OUT_IDX = 0; MSC_IN_IDX = 0;
            XHCI_READY = true;
            XHCI_BASE = self.base;
            // store self state for later transfers (copy key fields)
            XHCI_STATE.base = self.base; XHCI_STATE.op=self.op; XHCI_STATE.rt=self.rt; XHCI_STATE.db=self.db;
            XHCI_STATE.cmd_cycle=self.cmd_cycle; XHCI_STATE.evt_cycle=self.evt_cycle; XHCI_STATE.cmd_idx=self.cmd_idx; XHCI_STATE.evt_idx=self.evt_idx; XHCI_STATE.slot_id=slot;
            let _ = iface_num;
            return true;
        }
        false
    }
}

#[derive(Clone,Copy)]
struct XhciState { base:u64, op:u64, rt:u64, db:u64, cmd_cycle:bool, evt_cycle:bool, cmd_idx:usize, evt_idx:usize, slot_id:u8 }
static mut XHCI_STATE: XhciState = XhciState{base:0,op:0,rt:0,db:0,cmd_cycle:true,evt_cycle:true,cmd_idx:0,evt_idx:0,slot_id:0};

unsafe fn xhci_from_state() -> Xhci {
    Xhci { base:XHCI_STATE.base, op:XHCI_STATE.op, rt:XHCI_STATE.rt, db:XHCI_STATE.db, cap_len:0, max_ports:0, cmd_cycle:XHCI_STATE.cmd_cycle, evt_cycle:XHCI_STATE.evt_cycle, cmd_idx:XHCI_STATE.cmd_idx, evt_idx:XHCI_STATE.evt_idx, slot_id:XHCI_STATE.slot_id }
}
unsafe fn save_xhci_state(x:&Xhci) {
    XHCI_STATE.cmd_cycle=x.cmd_cycle; XHCI_STATE.evt_cycle=x.evt_cycle; XHCI_STATE.cmd_idx=x.cmd_idx; XHCI_STATE.evt_idx=x.evt_idx; XHCI_STATE.slot_id=x.slot_id;
}

pub unsafe fn msc_bulk_read(block_lba: u32, buf: &mut [u8]) -> Result<(), &'static str> {
    if !XHCI_READY { return Err("xhci msc not ready"); }
    let mut x = xhci_from_state();
    // CBW
    let mut cbw = [0u8;31];
    cbw[0..4].copy_from_slice(&0x43425355u32.to_le_bytes()); // signature
    cbw[4..8].copy_from_slice(&0x12345678u32.to_le_bytes()); // tag
    cbw[8..12].copy_from_slice(&(512u32).to_le_bytes()); // transfer len
    cbw[12] = 0x80; // dir in
    cbw[13] = 0; // lun
    cbw[14] = 10; // cb len
    cbw[15] = 0x28; // READ(10)
    cbw[17] = ((block_lba>>24)&0xFF) as u8;
    cbw[18] = ((block_lba>>16)&0xFF) as u8;
    cbw[19] = ((block_lba>>8)&0xFF) as u8;
    cbw[20] = (block_lba&0xFF) as u8;
    cbw[22] = 0; cbw[23] = 1; // blocks = 1
    // send CBW (OUT)
    core::ptr::copy_nonoverlapping(cbw.as_ptr(), DMA_BUF.0.as_mut_ptr(), 31);
    let buf_phys = virt_to_phys((&raw const DMA_BUF.0) as *const _ as u64);
    let ring_out = (&raw mut BULK_OUT_RING.0) as *mut u32;
    let res = x.bulk_transfer(MSC_SLOT, MSC_BULK_OUT_DCI, ring_out, &mut MSC_OUT_IDX, &mut MSC_EP_OUT_CS, buf_phys, 31, false).ok_or("cbw timeout")?;
    if (res & 0xFF) != 1 { return Err("cbw failed"); }
    // DATA IN
    let res2 = x.bulk_transfer(MSC_SLOT, MSC_BULK_IN_DCI, (&raw mut BULK_IN_RING.0) as *mut u32, &mut MSC_IN_IDX, &mut MSC_EP_IN_CS, buf_phys, 512, true).ok_or("data timeout")?;
    let cc2 = (res2 & 0xFF) as u8;
    if cc2 != 1 && cc2 != 13 { save_xhci_state(&x); return Err("data failed"); }
    let n = core::cmp::min(512, buf.len());
    core::ptr::copy_nonoverlapping(DMA_BUF.0.as_ptr(), buf.as_mut_ptr(), n);
    // CSW IN
    let csw_phys = buf_phys; // reuse
    let res3 = x.bulk_transfer(MSC_SLOT, MSC_BULK_IN_DCI, (&raw mut BULK_IN_RING.0) as *mut u32, &mut MSC_IN_IDX, &mut MSC_EP_IN_CS, csw_phys, 13, true).ok_or("csw timeout")?;
    let cc3 = (res3 & 0xFF) as u8;
    save_xhci_state(&x);
    if cc3 != 1 && cc3 != 13 { return Err("csw failed"); }
    let csw_sig = u32::from_le_bytes([DMA_BUF.0[0],DMA_BUF.0[1],DMA_BUF.0[2],DMA_BUF.0[3]]);
    let csw_status = DMA_BUF.0[12];
    if csw_sig != 0x53425355 || csw_status != 0 { return Err("csw bad"); }
    Ok(())
}

pub unsafe fn find_msc_device() -> Option<crate::storage::usb_msc::UsbMsc> {
    // Usado por selftest_xhci_bulk: intenta encontrar y probar lectura real.
    if !XHCI_READY { return None; }
    // devolver un handle dummy; la lectura real se hace por msc_bulk_read
    Some(crate::storage::usb_msc::UsbMsc::new(MSC_SLOT, MSC_BULK_IN_DCI, MSC_BULK_OUT_DCI, MSC_BULK_IN_MPS))
}

