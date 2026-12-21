//! Subsistema USB (Rust, base integrada).
//! - Escaneo PCI real de controladores USB (UHCI/OHCI/EHCI/xHCI)
//! - Modelo de dispositivos/descriptores
//! - Parser de politicas USBGuard (allow/block)
//! - Cola de eventos para toasts GUI
//!
//! Nota: enumeracion HID/MSD completa es incremental; esta fase integra la base.

use crate::arch::io::{inb, outl, inl};

pub mod uhci;
pub mod xhci;
pub mod usb_hid;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum UsbSpeed { Low, Full, High, Super }

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum UsbClass { Hid, MassStorage, Hub, Other(u8) }

#[derive(Clone, Copy, Debug)]
pub struct UsbController {
    pub bus: u8,
    pub dev: u8,
    pub func: u8,
    pub prog_if: u8, // 00 UHCI,10 OHCI,20 EHCI,30 xHCI
    pub mmio: u32,
}

#[derive(Clone, Copy, Debug)]
pub struct UsbDeviceInfo {
    pub vid: u16,
    pub pid: u16,
    pub class: u8,
    pub speed: UsbSpeed,
    pub authorized: bool,
}

#[derive(Clone, Copy)]
pub struct UsbRule {
    pub allow: bool,
    pub any: bool,
    pub vid: u16,
    pub pid: u16,
    pub class: u8,
    pub has_class: bool,
}

static mut CONTROLLERS: [Option<UsbController>; 8] = [None; 8];
static mut CTRL_COUNT: usize = 0;
pub(super) static mut DEVICES: [Option<UsbDeviceInfo>; 16] = [None; 16];
pub(super) static mut DEV_COUNT: usize = 0;
static mut RULES: [UsbRule; 8] = [UsbRule { allow: true, any: true, vid: 0, pid: 0, class: 0, has_class: false }; 8];
static mut RULE_COUNT: usize = 0;
static mut EVENTS: [[u8; 64]; 8] = [[0; 64]; 8];
static mut EVENT_N: usize = 0;

fn pci_cfg_addr(bus: u8, dev: u8, func: u8, offset: u8) -> u32 {
    (1u32 << 31)
        | ((bus as u32) << 16)
        | ((dev as u32) << 11)
        | ((func as u32) << 8)
        | ((offset as u32) & 0xFC)
}

fn pci_read32(bus: u8, dev: u8, func: u8, offset: u8) -> u32 {
    let addr = pci_cfg_addr(bus, dev, func, offset);
    unsafe { outl(0xCF8, addr); inl(0xCFC) }
}

fn pci_read16(bus: u8, dev: u8, func: u8, offset: u8) -> u16 {
    let v = pci_read32(bus, dev, func, offset & 0xFC);
    ((v >> ((offset & 2) * 8)) & 0xFFFF) as u16
}

pub(super) fn push_event(msg: &[u8]) {
    unsafe {
        let slot = EVENT_N % 8;
        EVENTS[slot] = [0; 64];
        let n = core::cmp::min(msg.len(), 64);
        EVENTS[slot][..n].copy_from_slice(&msg[..n]);
        EVENT_N += 1;
    }
}

pub fn events_count() -> usize { unsafe { EVENT_N } }
pub fn event_text(i: usize) -> &'static [u8] {
    unsafe {
        let idx = if EVENT_N <= 8 { i } else { (EVENT_N - 8 + i) % 8 };
        let s = &EVENTS[idx % 8];
        let mut n = 0usize; while n < 64 && s[n] != 0 { n += 1; }
        &s[..n]
    }
}

pub fn controllers() -> &'static [Option<UsbController>] { unsafe { &CONTROLLERS[..CTRL_COUNT] } }
pub fn controller_count() -> usize { unsafe { CTRL_COUNT } }
pub fn device_count() -> usize { unsafe { DEV_COUNT } }

pub fn parse_usguard(text: &[u8]) {
    unsafe { RULE_COUNT = 0; }
    let mut i = 0usize;
    while i < text.len() {
        // read line
        let start = i;
        while i < text.len() && text[i] != b'\n' { i += 1; }
        let mut line = &text[start..i];
        if i < text.len() { i += 1; }
        if line.ends_with(b"\r") { line = &line[..line.len()-1]; }
        while !line.is_empty() && (line[0]==b' '||line[0]==b'\t') { line=&line[1..]; }
        if line.is_empty() || line[0]==b'#' { continue; }
        let allow = line.starts_with(b"allow");
        let block = line.starts_with(b"block");
        if !allow && !block { continue; }
        let mut rule = UsbRule { allow, any: false, vid: 0, pid: 0, class: 0, has_class: false };
        if line.windows(3).any(|w| w==b"*:*") || line.windows(5).any(|w| w==b"id *:") {
            rule.any = true;
        }
        // parse id xxxx:yyyy
        if let Some(pos) = find_bytes(line, b"id ") {
            let rest = &line[pos+3..];
            if rest.len()>=9 && rest[4]==b':' {
                rule.vid = hex16(&rest[0..4]);
                rule.pid = hex16(&rest[5..9]);
            }
        }
        if let Some(pos) = find_bytes(line, b"with-interface ") {
            let rest = &line[pos+15..];
            if rest.len()>=2 {
                rule.class = hex8(&rest[0..2]);
                rule.has_class = true;
            }
        }
        unsafe {
            if RULE_COUNT < RULES.len() { RULES[RULE_COUNT] = rule; RULE_COUNT += 1; }
        }
    }
    push_event(b"[USB] Politica USBGuard cargada.");
}

fn find_bytes(hay: &[u8], needle: &[u8]) -> Option<usize> {
    if needle.len()>hay.len() { return None; }
    for i in 0..=hay.len()-needle.len() { if &hay[i..i+needle.len()]==needle { return Some(i); } }
    None
}
fn hex_val(b: u8) -> u16 {
    match b { b'0'..=b'9'=>(b-b'0') as u16, b'a'..=b'f'=>(b-b'a'+10) as u16, b'A'..=b'F'=>(b-b'A'+10) as u16, _=>0 }
}
fn hex8(s:&[u8]) -> u8 { ((hex_val(s[0])<<4)|hex_val(s[1])) as u8 }
fn hex16(s:&[u8]) -> u16 { (hex_val(s[0])<<12)|(hex_val(s[1])<<8)|(hex_val(s[2])<<4)|hex_val(s[3]) }

pub(super) fn is_allowed(vid:u16,pid:u16,class:u8) -> bool {
    unsafe {
        let mut allow = true; // default allow if no rules
        for i in 0..RULE_COUNT {
            let r = RULES[i];
            let mut m = r.any;
            if r.vid != 0 || r.pid != 0 { m = r.vid==vid && r.pid==pid; }
            if r.has_class { m = m || r.class == class; }
            if m { allow = r.allow; }
        }
        allow
    }
}

pub fn scan_pci_controllers() {
    unsafe { CTRL_COUNT = 0; DEV_COUNT = 0; }
    for bus in 0u8..=0u8 { // bus 0 suficiente para QEMU
        for dev in 0u8..32 {
            for func in 0u8..8 {
                let vendor = pci_read16(bus, dev, func, 0x00);
                if vendor == 0xFFFF { if func==0 { break; } continue; }
                let class_reg = pci_read32(bus, dev, func, 0x08);
                let class = ((class_reg >> 24) & 0xFF) as u8;
                let subclass = ((class_reg >> 16) & 0xFF) as u8;
                let prog_if = ((class_reg >> 8) & 0xFF) as u8;
                if class == 0x0C && subclass == 0x03 {
                    let bar0 = pci_read32(bus, dev, func, 0x10);
                    let ctrl = UsbController { bus, dev, func, prog_if, mmio: bar0 & 0xFFFF_FFF0 };
                    unsafe {
                        if CTRL_COUNT < CONTROLLERS.len() { CONTROLLERS[CTRL_COUNT] = Some(ctrl); CTRL_COUNT += 1; }
                    }
                    let msg = match prog_if {
                        0x00 => b"[USB] Controlador UHCI detectado (PCI)" as &[u8],
                        0x10 => b"[USB] Controlador OHCI detectado (PCI)",
                        0x20 => b"[USB] Controlador EHCI detectado (PCI)",
                        0x30 => b"[USB] Controlador xHCI detectado (PCI)",
                        _ => b"[USB] Controlador USB detectado (PCI)",
                    };
                    push_event(msg);
                }
                if func == 0 {
                    let header = ((pci_read32(bus,dev,func,0x0C) >> 16) & 0xFF) as u8;
                    if header & 0x80 == 0 { /* single function */ }
                }
            }
        }
    }
    if unsafe{CTRL_COUNT} == 0 { push_event(b"[USB] Sin controladores USB PCI (o no accesibles)."); }
}

#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct UsbSetupPacket {
    pub bm_request_type: u8,
    pub b_request: u8,
    pub w_value: u16,
    pub w_index: u16,
    pub w_length: u16,
}

#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct UsbDeviceDescriptor {
    pub b_length: u8,
    pub b_descriptor_type: u8,
    pub bcd_usb: u16,
    pub b_device_class: u8,
    pub b_device_sub_class: u8,
    pub b_device_protocol: u8,
    pub b_max_packet_size0: u8,
    pub id_vendor: u16,
    pub id_product: u16,
    pub bcd_device: u16,
    pub i_manufacturer: u8,
    pub i_product: u8,
    pub i_serial_number: u8,
    pub b_num_configurations: u8,
}

#[derive(Clone, Copy, Debug)]
pub enum HidKind { Keyboard, Mouse, Other }

pub fn probe_ehci(ctrl: UsbController) {
    if ctrl.mmio == 0 { return; }
    let base = ctrl.mmio as usize;
    // EHCI CAPLENGTH/HCCPARAMS (MMIO identity-mapped)
    let cap = unsafe { core::ptr::read_volatile(base as *const u32) };
    let cap_len = (cap & 0xFF) as usize;
    let hcsparams = unsafe { core::ptr::read_volatile((base + 4) as *const u32) };
    let ports = (hcsparams & 0x0F) as u8;
    let _op = base + cap_len;
    let msg = b"[USB] EHCI MMIO detectado (puertos activos).";
    push_event(msg);
    let mut line=[0u8;64];
    let p = b"[USB] EHCI puertos=";
    line[..p.len()].copy_from_slice(p);
    line[p.len()] = b'0' + (ports % 10);
    push_event(&line[..p.len()+1]);
}

pub fn hid_report_kind(report: &[u8]) -> HidKind {
    // Heuristica minima: teclado = usage page 0x01 usage 0x06, raton = usage 0x02
    let mut i=0usize;
    while i+2 < report.len() {
        if report[i]==0x05 && report[i+1]==0x01 && report.get(i+2)==Some(&0x09) {
            if report.get(i+3)==Some(&0x06) { return HidKind::Keyboard; }
            if report.get(i+3)==Some(&0x02) { return HidKind::Mouse; }
        }
        i+=1;
    }
    HidKind::Other
}

#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct Cbw { // USB Mass Storage Bulk-Only CBW
    pub signature: u32,
    pub tag: u32,
    pub data_transfer_length: u32,
    pub flags: u8,
    pub lun: u8,
    pub cb_length: u8,
    pub cb: [u8; 16],
}

#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct Csw {
    pub signature: u32,
    pub tag: u32,
    pub data_residue: u32,
    pub status: u8,
}

pub const CBW_SIGNATURE: u32 = 0x43425355;
pub const CSW_SIGNATURE: u32 = 0x53425355;

#[repr(C)]
#[derive(Clone, Copy, Default, Debug)]
pub struct HidBootKeyboardReport {
    pub modifiers: u8,
    pub reserved: u8,
    pub keys: [u8; 6],
}

#[repr(C)]
#[derive(Clone, Copy, Default, Debug)]
pub struct HidBootMouseReport {
    pub buttons: u8,
    pub x: i8,
    pub y: i8,
    pub wheel: i8,
}

pub fn hid_keyboard_to_scancode(report: &HidBootKeyboardReport) -> Option<u8> {
    // Mapeo mínimo HID usage -> scancode set 1 (teclas comunes)
    let k = report.keys[0];
    match k {
        0x04..=0x1D => Some(0x1E + (k-0x04)), // a-z aproximado (parcial)
        0x1E..=0x27 => Some(0x02 + (k-0x1E)), // 1-9,0
        0x28 => Some(0x1C), // Enter
        0x29 => Some(0x01), // Esc
        0x2A => Some(0x0E), // Backspace
        0x2C => Some(0x39), // Space
        _ => None,
    }
}

fn uhci_portsc(base: u16, port: u16) -> u16 {
    unsafe { crate::arch::io::inw(base + port) }
}

fn probe_uhci(ctrl: UsbController) {
    // UHCI BAR4 es IO base (bit0=1)
    let bar4 = unsafe { pci_read32(ctrl.bus, ctrl.dev, ctrl.func, 0x20) };
    let io_base = (bar4 & 0xFFFC) as u16;
    if io_base == 0 { push_event(b"[USB] UHCI sin IO base valida."); return; }
    push_event(b"[USB] UHCI detectado (IO base activa).");
    // Leer PORTSC1/2 (0x10,0x12)
    for (idx, off) in [(1u8, 0x10u16), (2u8, 0x12u16)].iter() {
        let st = uhci_portsc(io_base, *off);
        let connected = (st & 0x0001) != 0;
        let low_speed = (st & 0x0100) != 0;
        if connected {
            let mut line=[0u8;64];
            let p=b"[USB] UHCI puerto ";
            line[..p.len()].copy_from_slice(p);
            line[p.len()]=b'0'+*idx;
            let s: &[u8] = if low_speed { b": dispositivo conectado (low-speed)" } else { b": dispositivo conectado (full-speed)" };
            let end=p.len()+1;
            let n=core::cmp::min(s.len(), 64-end);
            line[end..end+n].copy_from_slice(&s[..n]);
            push_event(&line[..end+n]);
            let info = UsbDeviceInfo { vid:0, pid:0, class:0, speed: if low_speed { UsbSpeed::Low } else { UsbSpeed::Full }, authorized: is_allowed(0,0,0) };
            unsafe { if DEV_COUNT < DEVICES.len() { DEVICES[DEV_COUNT]=Some(info); DEV_COUNT+=1; } }
        }
    }
    // Intentar init de teclado HID boot por UHCI (real, polling)
    uhci::set_io_base(io_base);
    uhci::init(io_base);
}

fn probe_ohci(ctrl: UsbController) {
    if ctrl.mmio == 0 { push_event(b"[USB] OHCI sin MMIO."); return; }
    let base = ctrl.mmio as usize;
    let rev = unsafe { core::ptr::read_volatile(base as *const u32) };
    let _ = rev;
    push_event(b"[USB] OHCI MMIO detectado (init parcial).");
}

fn probe_xhci(ctrl: UsbController) {
    if ctrl.mmio == 0 { push_event(b"[USB] xHCI sin MMIO."); return; }
    // enable memory space + bus master
    let cmd = pci_read32(ctrl.bus, ctrl.dev, ctrl.func, 0x04);
    unsafe { crate::arch::io::outl(0xCF8, pci_cfg_addr(ctrl.bus,ctrl.dev,ctrl.func,0x04)); crate::arch::io::outl(0xCFC, cmd | 0x06); }
    let bar0 = pci_read32(ctrl.bus, ctrl.dev, ctrl.func, 0x10);
    let bar1 = pci_read32(ctrl.bus, ctrl.dev, ctrl.func, 0x14);
    let base = ((bar0 as u64 & 0xFFFF_FFF0) | ((bar1 as u64) << 32)) as usize;
    let cap = unsafe { core::ptr::read_volatile(base as *const u32) };
    let _caplen = (cap & 0xFF) as usize;
    let hcs1 = unsafe { core::ptr::read_volatile((base + 4) as *const u32) };
    let ports = ((hcs1 >> 24) & 0xFF) as u8;
    push_event(b"[USB] xHCI MMIO detectado.");
    let mut line=[0u8;64]; let p=b"[USB] xHCI puertos="; line[..p.len()].copy_from_slice(p);
    line[p.len()] = b'0' + (ports % 10);
    push_event(&line[..p.len()+1]);
    let ctrl2 = UsbController { mmio: base as u32, ..ctrl };
    unsafe { xhci::selftest_ctrl(&ctrl2); }
}

pub fn init() {
    scan_pci_controllers();
    let mut i=0usize;
    while i < unsafe{CTRL_COUNT} {
        if let Some(ctrl) = unsafe{CONTROLLERS[i]} {
            match ctrl.prog_if {
                0x00 => probe_uhci(ctrl),
                0x10 => probe_ohci(ctrl),
                0x20 => probe_ehci(ctrl),
                0x30 => probe_xhci(ctrl),
                _ => push_event(b"[USB] Controlador USB desconocido."),
            }
        }
        i+=1;
    }
}

pub fn poll() {
    // Polling USB real (incremental): actualmente detección/probe en init.
    // HID USB por interrupción se integrará aquí (UHCI/xHCI) cuando el
    // controlador de transferencia esté implementado.
}

pub fn policy_summary_line(out: &mut [u8; 48]) {
    let msg = b"USBGuard: reglas activas";
    out[..msg.len()].copy_from_slice(msg);
}
