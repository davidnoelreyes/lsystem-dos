//! UHCI (USB 1.1) mínimo, real (QEMU PIIX3 / i440fx).
//! Objetivo: teclado HID boot-protocol por polling (sin IRQ USB).
//! Limitación: implementación incremental; suficiente para QEMU y hardware UHCI simple.

use crate::arch::io::{inw, outw, inl, outl};
use super::{UsbSetupPacket, HidBootKeyboardReport, UsbDeviceInfo, UsbSpeed};


const REG_USBCMD: u16 = 0x00;
const REG_USBSTS: u16 = 0x02;
const REG_USBINTR: u16 = 0x04;
const REG_FRNUM: u16 = 0x06;
const REG_FRBASEADD: u16 = 0x08;
const REG_PORTSC1: u16 = 0x10;
const REG_PORTSC2: u16 = 0x12;

const USBCMD_RUN: u16 = 1 << 0;
const USBCMD_HCRESET: u16 = 1 << 1;
const USBCMD_GRESET: u16 = 1 << 2;
const USBCMD_MAXP: u16 = 1 << 7;

const PORTSC_CCS: u16 = 1 << 0;
const PORTSC_CSC: u16 = 1 << 1;
const PORTSC_PED: u16 = 1 << 2;
const PORTSC_PR: u16 = 1 << 9;
const PORTSC_LSDA: u16 = 1 << 8; // low speed

#[repr(C, align(16))]
#[derive(Clone, Copy, Default)]
struct Td {
    link: u32,
    ctrl: u32,
    token: u32,
    buffer: u32,
}

#[repr(C, align(16))]
#[derive(Clone, Copy, Default)]
struct Qh {
    head: u32,
    element: u32,
}

const TD_CTRL_ACTLEN: u32 = 0x7FF;
const TD_CTRL_ACTIVE: u32 = 1 << 23;
const TD_CTRL_IOC: u32 = 1 << 24;
const TD_CTRL_C_ERR: u32 = 3 << 27;
const TD_CTRL_LS: u32 = 1 << 26;

const PID_IN: u32 = 0x69;
const PID_OUT: u32 = 0xE1;
const PID_SETUP: u32 = 0x2D;

static mut FRAME_LIST: [u32; 1024] = [0; 1024];
static mut QH: Qh = Qh { head: 1, element: 1 };
static mut TDS: [Td; 8] = [Td { link:1, ctrl:0, token:0, buffer:0 }; 8];
static mut DMA_BUF: [u8; 256] = [0; 256];
static mut LAST_KEY: [u8; 8] = [0; 8];
static mut KEYBOARD_ADDR: u8 = 0;
static mut KEYBOARD_EP: u8 = 1;
static mut KEYBOARD_MAXP: u8 = 8;
static mut KEYBOARD_LS: bool = false;
static mut READY: bool = false;
static mut MOUSE_ADDR: u8 = 0;
static mut MOUSE_LS: bool = false;
static mut MOUSE_READY: bool = false;
static mut LAST_MOUSE: [u8; 4] = [0; 4];

fn ptr_phys<T>(p: *const T) -> u32 { p as u32 }
fn td_link(ptr: u32, depth: bool) -> u32 { (ptr & 0xFFFF_FFF0) | if depth { 1<<2 } else { 0 } }
fn td_token(pid: u32, addr: u8, endp: u8, toggle: u8, maxlen: usize) -> u32 {
    let len_field = if maxlen == 0 { 0x7FFu32 } else { ((maxlen as u32) - 1) & 0x7FF };
    (pid & 0xFF) | ((addr as u32 & 0x7F) << 8) | ((endp as u32 & 0x0F) << 15) | ((toggle as u32 & 1) << 19) | (len_field << 21)
}

unsafe fn wait_td(i: usize) -> bool {
    for _ in 0..1_000_000u32 {
        let ctrl = core::ptr::read_volatile(&TDS[i].ctrl);
        if (ctrl & TD_CTRL_ACTIVE) == 0 {
            // error bits?
            let err = (ctrl >> 16) & 0xFF;
            return err == 0 || (ctrl & TD_CTRL_ACTLEN) != TD_CTRL_ACTLEN;
        }
        core::hint::spin_loop();
    }
    false
}

unsafe fn run_qh(io: u16) {
    QH.element = ptr_phys(&TDS[0] as *const Td);
    for i in 0..1024 { FRAME_LIST[i] = ptr_phys(&QH as *const Qh) | 0x2; } // QH
    outl(io + REG_FRBASEADD, ptr_phys(FRAME_LIST.as_ptr()) as u32);
    outw(io + REG_FRNUM, 0);
    // clear status
    outw(io + REG_USBSTS, 0xFFFF);
    outw(io + REG_USBCMD, USBCMD_RUN | USBCMD_MAXP);
}

unsafe fn stop(io: u16) { outw(io + REG_USBCMD, 0); }

unsafe fn control_transfer(io: u16, addr: u8, ls: bool, setup: UsbSetupPacket, data_out: bool, data_len: usize, data_off: usize) -> bool {
    // SETUP TD
    let setup_bytes: [u8;8] = core::mem::transmute(setup);
    DMA_BUF[..8].copy_from_slice(&setup_bytes);
    let ctrl_base = TD_CTRL_C_ERR | if ls { TD_CTRL_LS } else { 0 };
    TDS[0] = Td {
        link: td_link(ptr_phys(&TDS[1] as *const Td), true),
        ctrl: ctrl_base | TD_CTRL_ACTIVE,
        token: td_token(PID_SETUP, addr, 0, 0, 8),
        buffer: ptr_phys(DMA_BUF.as_ptr()),
    };
    let mut next = 1usize;
    let mut remaining = data_len;
    let mut off = data_off;
    let pid = if data_out { PID_OUT } else { PID_IN };
    let mut toggle = 1u8;
    while remaining > 0 && next < 6 {
        let chunk = core::cmp::min(remaining, 8);
        TDS[next] = Td {
            link: td_link(ptr_phys(&TDS[next+1] as *const Td), true),
            ctrl: ctrl_base | TD_CTRL_ACTIVE,
            token: td_token(pid, addr, 0, toggle, chunk),
            buffer: ptr_phys(DMA_BUF.as_ptr().add(off)),
        };
        toggle ^= 1;
        off += chunk;
        remaining -= chunk;
        next += 1;
    }
    // STATUS stage (opposite direction, DATA1)
    let status_pid = if data_out || data_len==0 { PID_IN } else { PID_OUT };
    TDS[next] = Td {
        link: 1,
        ctrl: ctrl_base | TD_CTRL_ACTIVE | TD_CTRL_IOC,
        token: td_token(status_pid, addr, 0, 1, 0),
        buffer: 0,
    };
    for j in (next+1)..8 { TDS[j] = Td { link:1, ctrl:0, token:0, buffer:0 }; }
    run_qh(io);
    let ok = wait_td(next);
    stop(io);
    ok
}

unsafe fn init_hid_device(io_base: u16, port_off: u16, ls: bool, addr: u8) -> (bool,u8,u8,u8) {
    // (ok, kind:1=kbd 2=mouse 0=unknown, ep_in, maxp)
    let mut v = inw(io_base + port_off);
    outw(io_base + port_off, v | PORTSC_PR);
    for _ in 0..200000 { core::hint::spin_loop(); }
    v = inw(io_base + port_off);
    outw(io_base + port_off, v & !PORTSC_PR);
    for _ in 0..200000 { core::hint::spin_loop(); }
    let v2 = inw(io_base + port_off);
    outw(io_base + port_off, (v2 | PORTSC_PED) & !PORTSC_CSC);
    for _ in 0..100000 { core::hint::spin_loop(); }

    // GET_DESCRIPTOR (device, 8 bytes) desde addr 0 (best-effort)
    let setup = UsbSetupPacket { bm_request_type:0x80, b_request:0x06, w_value:0x0100, w_index:0, w_length:8 };
    let _ = control_transfer(io_base, 0, ls, setup, false, 8, 16);
    let setup = UsbSetupPacket { bm_request_type:0x00, b_request:0x05, w_value:addr as u16, w_index:0, w_length:0 };
    if !control_transfer(io_base, 0, ls, setup, false, 0, 16) { return (false,0,1,8); }
    for _ in 0..100000 { core::hint::spin_loop(); }

    let mut iface_class=0u8; let mut iface_proto=0u8; let mut ep_in=1u8; let mut ep_max=8u8;
    let setup = UsbSetupPacket { bm_request_type:0x80, b_request:0x06, w_value:0x0100, w_index:0, w_length:18 };
    if control_transfer(io_base, addr, ls, setup, false, 18, 16) {
        let vid = (DMA_BUF[24] as u16) | ((DMA_BUF[25] as u16) << 8);
        let pid = (DMA_BUF[26] as u16) | ((DMA_BUF[27] as u16) << 8);
        let mut line=[0u8;64]; let pfx=b"[USB] HID dev VID:PID=";
        line[..pfx.len()].copy_from_slice(pfx);
        let hex=b"0123456789ABCDEF";
        let mut o=pfx.len();
        for v in [vid,pid] { line[o]=hex[((v>>12)&0xF) as usize]; line[o+1]=hex[((v>>8)&0xF) as usize]; line[o+2]=hex[((v>>4)&0xF) as usize]; line[o+3]=hex[(v&0xF) as usize]; o+=4; if o==pfx.len()+4 { line[o]=b':'; o+=1; } }
        super::push_event(&line[..o]);
    }
    let setup = UsbSetupPacket { bm_request_type:0x80, b_request:0x06, w_value:0x0200, w_index:0, w_length:9 };
    if control_transfer(io_base, addr, ls, setup, false, 9, 16) {
        let total = (DMA_BUF[16+2] as u16) | ((DMA_BUF[16+3] as u16) << 8);
        let t = core::cmp::min(total as usize, 64);
        let setup = UsbSetupPacket { bm_request_type:0x80, b_request:0x06, w_value:0x0200, w_index:0, w_length:t as u16 };
        if control_transfer(io_base, addr, ls, setup, false, t, 16) {
            let mut i=0usize;
            while i+2 <= t {
                let len = DMA_BUF[16+i] as usize;
                let dtype = DMA_BUF[16+i+1];
                if len==0 { break; }
                if dtype==0x04 && i+9 <= t { iface_class = DMA_BUF[16+i+5]; iface_proto = DMA_BUF[16+i+7]; }
                if dtype==0x05 && i+7 <= t {
                    let a = DMA_BUF[16+i+2]; let attr = DMA_BUF[16+i+3] & 0x3;
                    if (a & 0x80)!=0 && attr==0x03 { ep_in = a & 0x0F; ep_max = DMA_BUF[16+i+4]; }
                }
                i += len;
            }
            let mut line=[0u8;64]; let pfx=b"[USB] HID iface class/proto/ep=";
            line[..pfx.len()].copy_from_slice(pfx);
            let hex=b"0123456789ABCDEF";
            let mut o=pfx.len();
            line[o]=hex[((iface_class>>4)&0xF) as usize]; line[o+1]=hex[(iface_class&0xF) as usize]; line[o+2]=b'/'; o+=3;
            line[o]=hex[((iface_proto>>4)&0xF) as usize]; line[o+1]=hex[(iface_proto&0xF) as usize]; line[o+2]=b'/'; o+=3;
            line[o]=b'0'+(ep_in%10); o+=1;
            super::push_event(&line[..o]);
        }
    }
    // SET_CONFIGURATION 1
    let setup = UsbSetupPacket { bm_request_type:0x00, b_request:0x09, w_value:1, w_index:0, w_length:0 };
    let _ = control_transfer(io_base, addr, ls, setup, false, 0, 16);
    // SET_PROTOCOL boot
    let setup = UsbSetupPacket { bm_request_type:0x21, b_request:0x0B, w_value:0, w_index:0, w_length:0 };
    let _ = control_transfer(io_base, addr, ls, setup, false, 0, 16);
    // SET_IDLE 0
    let setup = UsbSetupPacket { bm_request_type:0x21, b_request:0x0A, w_value:0, w_index:0, w_length:0 };
    let _ = control_transfer(io_base, addr, ls, setup, false, 0, 16);

    // Intentar leer HID Report Descriptor para clasificar mejor (real, best-effort)
    let setup = UsbSetupPacket { bm_request_type:0x81, b_request:0x06, w_value:0x2200, w_index:0, w_length:64 };
    if control_transfer(io_base, addr, ls, setup, false, 64, 16) {
        let rep = &DMA_BUF[16..16+64];
        match super::hid_report_kind(rep) {
            super::HidKind::Mouse => { return (true,2,if ep_in==0{1}else{ep_in}, if ep_max==0{8}else{ep_max}); }
            super::HidKind::Keyboard => { return (true,1,if ep_in==0{1}else{ep_in}, if ep_max==0{8}else{ep_max}); }
            _ => {}
        }
    }
    let kind = if iface_proto==2 {2} else if iface_proto==1 || iface_class==3 {1} else {0};
    (true, kind, if ep_in==0{1}else{ep_in}, if ep_max==0{8}else{ep_max})
}

pub fn init(io_base: u16) {
    unsafe {
        READY=false; KEYBOARD_ADDR=0; LAST_KEY=[0;8];
        MOUSE_READY=false; MOUSE_ADDR=0; LAST_MOUSE=[0;4];
        // reset controller
        outw(io_base + REG_USBCMD, 0);
        outw(io_base + REG_USBCMD, USBCMD_GRESET);
        for _ in 0..100000 { core::hint::spin_loop(); }
        outw(io_base + REG_USBCMD, 0);
        outw(io_base + REG_USBINTR, 0);
        outw(io_base + REG_USBSTS, 0xFFFF);

        let mut next_addr: u8 = 1;
        for off in [REG_PORTSC1, REG_PORTSC2] {
            let v = inw(io_base + off);
            if (v & PORTSC_CCS) == 0 { continue; }
            let ls = (v & PORTSC_LSDA)!=0;
            let (ok, kind, ep, maxp) = init_hid_device(io_base, off, ls, next_addr);
            if !ok { continue; }
            match kind {
                2 => {
                    MOUSE_ADDR = next_addr; MOUSE_LS = ls; MOUSE_READY=true;
                    super::push_event(b"[USB] UHCI HID mouse listo (polling).");
                }
                _ => {
                    KEYBOARD_ADDR = next_addr; KEYBOARD_LS = ls; KEYBOARD_EP = ep; KEYBOARD_MAXP = core::cmp::min(maxp,8); READY=true;
                    super::push_event(b"[USB] UHCI HID teclado listo (polling).");
                }
            }
            let info = UsbDeviceInfo { vid:0, pid:0, class:0x03, speed: if ls { UsbSpeed::Low } else { UsbSpeed::Full }, authorized: super::is_allowed(0,0,0x03) };
            let dc = super::DEV_COUNT;
            if dc < super::DEVICES.len() { super::DEVICES[dc]=Some(info); super::DEV_COUNT = dc+1; }
            next_addr += 1;
            if next_addr > 4 { break; }
        }
    }
}

pub fn poll_mouse() {
    unsafe {
        if !MOUSE_READY || MOUSE_ADDR == 0 { return; }
        let io = IO_BASE;
        if io == 0 { return; }
        DMA_BUF[48..52].fill(0);
        let ctrl_base = TD_CTRL_C_ERR | if MOUSE_LS { TD_CTRL_LS } else { 0 };
        TDS[0] = Td {
            link: 1,
            ctrl: ctrl_base | TD_CTRL_ACTIVE | TD_CTRL_IOC,
            token: td_token(PID_IN, MOUSE_ADDR, 1, 0, 4),
            buffer: ptr_phys(DMA_BUF.as_ptr().add(48)),
        };
        run_qh(io);
        let ok = wait_td(0);
        stop(io);
        if !ok { return; }
        let b0 = DMA_BUF[48]; let dx = DMA_BUF[49] as i8 as i32; let dy = DMA_BUF[50] as i8 as i32;
        if b0 == LAST_MOUSE[0] && dx == LAST_MOUSE[1] as i8 as i32 && dy == LAST_MOUSE[2] as i8 as i32 { return; }
        LAST_MOUSE[0]=b0; LAST_MOUSE[1]=DMA_BUF[49]; LAST_MOUSE[2]=DMA_BUF[50];
        crate::drivers::ps2::inject_mouse(dx, dy, b0 & 0x07);
    }
}

fn hid_usage_to_set1(usage: u8) -> Option<u8> {
    Some(match usage {
        0x04..=0x1D => 0x1E + (usage - 0x04), // A-Z
        0x1E..=0x26 => 0x02 + (usage - 0x1E), // 1-9
        0x27 => 0x0B, // 0
        0x28 => 0x1C, // Enter
        0x29 => 0x01, // Esc
        0x2A => 0x0E, // Backspace
        0x2B => 0x0F, // Tab
        0x2C => 0x39, // Space
        0x2D => 0x0C, // -
        0x2E => 0x0D, // =
        0x2F => 0x1A, // [
        0x30 => 0x1B, // ]
        0x31 => 0x2B, // backslash
        0x33 => 0x27, // ;
        0x34 => 0x28, // '
        0x35 => 0x29, // `
        0x36 => 0x33, // ,
        0x37 => 0x34, // .
        0x38 => 0x35, // /
        0x39 => 0x3A, // Caps
        0x3A..=0x45 => 0x3B + (usage - 0x3A), // F1-F12
        0x4F => 0x4D, // Right
        0x50 => 0x4B, // Left
        0x51 => 0x50, // Down
        0x52 => 0x48, // Up
        _ => return None,
    })
}

pub fn poll_keyboard() -> Option<HidBootKeyboardReport> {
    unsafe {
        if !READY || KEYBOARD_ADDR == 0 { return None; }
        let io = IO_BASE;
        if io == 0 { return None; }
        DMA_BUF[32..40].fill(0);
        let ctrl_base = TD_CTRL_C_ERR | if KEYBOARD_LS { TD_CTRL_LS } else { 0 };
        TDS[0] = Td {
            link: 1,
            ctrl: ctrl_base | TD_CTRL_ACTIVE | TD_CTRL_IOC,
            token: td_token(PID_IN, KEYBOARD_ADDR, KEYBOARD_EP, 0, core::cmp::min(KEYBOARD_MAXP as usize,8)),
            buffer: ptr_phys(DMA_BUF.as_ptr().add(32)),
        };
        run_qh(io);
        let ok = wait_td(0);
        stop(io);
        if !ok { return None; }
        let mut report = HidBootKeyboardReport::default();
        report.modifiers = DMA_BUF[32];
        report.reserved = DMA_BUF[33];
        report.keys.copy_from_slice(&DMA_BUF[34..40]);
        if report.keys == LAST_KEY[2..8] && report.modifiers == LAST_KEY[0] { return None; }
        // diff keys: releases
        for i in 0..6 {
            let old = LAST_KEY[2+i];
            if old == 0 { continue; }
            let mut still=false;
            for j in 0..6 { if report.keys[j]==old { still=true; break; } }
            if !still { if let Some(sc)=hid_usage_to_set1(old) { crate::drivers::ps2::inject_scancode(sc | 0x80); } }
        }
        // presses
        for j in 0..6 {
            let newk = report.keys[j];
            if newk == 0 { continue; }
            let mut was=false;
            for i in 0..6 { if LAST_KEY[2+i]==newk { was=true; break; } }
            if !was { if let Some(sc)=hid_usage_to_set1(newk) { crate::drivers::ps2::inject_scancode(sc); } }
        }
        // modifiers (shift/ctrl/alt basic)
        let oldm = LAST_KEY[0]; let newm = report.modifiers;
        let mods = [(0x02u8,0x2Au8),(0x20u8,0x36u8),(0x01u8,0x1Du8),(0x10u8,0x1Du8),(0x04u8,0x38u8),(0x40u8,0x38u8)];
        for (bit,sc) in mods.iter() {
            let was = (oldm & bit)!=0; let now=(newm & bit)!=0;
            if now && !was { crate::drivers::ps2::inject_scancode(*sc); }
            if !now && was { crate::drivers::ps2::inject_scancode(*sc | 0x80); }
        }
        LAST_KEY[0]=report.modifiers; LAST_KEY[1]=report.reserved; LAST_KEY[2..8].copy_from_slice(&report.keys);
        Some(report)
    }
}

static mut IO_BASE: u16 = 0;
pub fn set_io_base(io: u16) { unsafe { IO_BASE = io; } }
pub fn has_keyboard() -> bool { unsafe { READY } }
