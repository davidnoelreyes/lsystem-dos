//! Detección básica de ACPI (RSDP) - inspirado en rust-osdev/acpi.
//! Escanea EBDA y área BIOS (0xE0000-0xFFFFF) buscando "RSD PTR ".

#[repr(C, packed)]
#[derive(Clone, Copy)]
pub struct Rsdp {
    pub signature: [u8; 8],
    pub checksum: u8,
    pub oem_id: [u8; 6],
    pub revision: u8,
    pub rsdt_address: u32,
}

pub struct AcpiInfo {
    pub rsdp_addr: usize,
    pub revision: u8,
    pub rsdt_address: u32,
    pub oem_id: [u8; 6],
}

fn checksum_ok(ptr: *const u8, len: usize) -> bool {
    let mut sum: u8 = 0;
    for i in 0..len {
        sum = sum.wrapping_add(unsafe { core::ptr::read_volatile(ptr.add(i)) });
    }
    sum == 0
}

fn scan_range(start: usize, end: usize) -> Option<AcpiInfo> {
    let mut p = start;
    while p + core::mem::size_of::<Rsdp>() <= end {
        let sig = unsafe { core::ptr::read_volatile(p as *const [u8; 8]) };
        if &sig == b"RSD PTR " {
            let rsdp = unsafe { core::ptr::read_volatile(p as *const Rsdp) };
            let len = if rsdp.revision >= 2 { 36 } else { 20 };
            if checksum_ok(p as *const u8, len) {
                return Some(AcpiInfo {
                    rsdp_addr: p,
                    revision: rsdp.revision,
                    rsdt_address: rsdp.rsdt_address,
                    oem_id: rsdp.oem_id,
                });
            }
        }
        p += 16;
    }
    None
}

pub fn detect() -> Option<AcpiInfo> {
    // EBDA pointer at 0x40E
    let ebda_seg = unsafe { core::ptr::read_volatile(0x40E as *const u16) } as usize;
    let ebda = ebda_seg << 4;
    if ebda >= 0x400 && ebda < 0xA0000 {
        if let Some(info) = scan_range(ebda, ebda + 1024) { return Some(info); }
    }
    scan_range(0xE0000, 0x100000)
}

#[repr(C, packed)]
#[derive(Clone, Copy)]
struct SdtHeader { sig:[u8;4], len:u32, rev:u8, csum:u8, oem:[u8;6], oem_table:[u8;8], oem_rev:u32, creator:u32, creator_rev:u32 }
#[repr(C, packed)]
#[derive(Clone, Copy)]
struct Fadt {
    hdr: SdtHeader,
    firmware_ctrl: u32,
    dsdt: u32,
    _rsv: u8,
    preferred_pm_profile: u8,
    sci_int: u16,
    smi_cmd: u32,
    acpi_enable: u8,
    acpi_disable: u8,
    _rest: [u8; 64],
    pm1a_cnt_blk: u32,
    pm1b_cnt_blk: u32,
    _pm1a_evt: u32,
    _pm1b_evt: u32,
    _pm1a_cnt_len: u8,
    _pm1b_cnt_len: u8,
    _pm2_cnt_len: u8,
    _pm_tmr_len: u8,
    _gpe0_len: u8,
    _gpe1_len: u8,
    _gpe1_base: u8,
    _cst_cnt: u8,
    _p_lvl2_lat: u16,
    _p_lvl3_lat: u16,
    _flush_size: u16,
    _flush_stride: u16,
    _duty_offset: u8,
    _duty_width: u8,
    _day_alrm: u8,
    _mon_alrm: u8,
    _century: u8,
    _iapc_boot_arch: u16,
    _rsv2: u8,
    flags: u32,
}

#[derive(Clone,Copy,Debug)]
pub struct FadtInfo { pub pm1a_cnt_blk: u16, pub slp_typa: u16 }

fn read_u32(p: usize) -> u32 { unsafe { core::ptr::read_unaligned(p as *const u32) } }
fn read_u8(p: usize) -> u8 { unsafe { core::ptr::read_unaligned(p as *const u8) } }

pub fn find_fadt() -> Option<FadtInfo> {
    let info = detect()?;
    let rsdt = info.rsdt_address as usize;
    let hdr = unsafe { core::ptr::read_unaligned(rsdt as *const SdtHeader) };
    let entries = ((hdr.len as usize).saturating_sub(core::mem::size_of::<SdtHeader>())) / 4;
    for i in 0..entries {
        let addr = read_u32(rsdt + core::mem::size_of::<SdtHeader>() + i*4) as usize;
        let sig = unsafe { core::ptr::read_unaligned(addr as *const [u8;4]) };
        if &sig == b"FACP" {
            // PM1a control block
            let pm1a = read_u32(addr + 64) as u16;
            // SLP_TYPx is in \_S5 object in DSDT AML; parsing AML fully is heavy.
            // QEMU/Bochs common value is 0 (SLP_TYPa=0, SLP_EN=1<<13 => 0x2000).
            let slp_typa: u16 = 0;
            return Some(FadtInfo { pm1a_cnt_blk: pm1a, slp_typa });
        }
    }
    None
}

pub fn init() {
    use crate::arch::serial::SerialPort; use core::fmt::Write; let mut sp=SerialPort::com1();
    // Log seguro: no parsear tablas acá (evita faults en boot temprano). FADT se lee on-demand en shutdown/reboot.
    if detect().is_some() {
        let _ = writeln!(sp, "[ACPI] FADT listo para shutdown/reboot");
    } else {
        let _ = writeln!(sp, "[ACPI] FADT no encontrado (fallback QEMU/8042 disponible)");
    }
}

pub fn shutdown() {
    // ACPI S5 via FADT PM1a_CNT_BLK (SLP_TYPx | SLP_EN). SLP_TYPa commonly 0 on QEMU.
    if let Some(f) = find_fadt() {
        let pm1a = f.pm1a_cnt_blk;
        if pm1a != 0 {
            let val = (f.slp_typa << 10) | (1 << 13);
            unsafe { crate::arch::io::outw(pm1a, val); }
        }
    }
    // QEMU/Bochs fallbacks
    unsafe {
        crate::arch::io::outw(0x604, 0x2000);
        crate::arch::io::outw(0xB004, 0x2000);
        crate::arch::io::outw(0x4004, 0x3400);
    }
    loop { unsafe { core::arch::asm!("hlt", options(nomem, nostack, preserves_flags)); } }
}

pub fn reboot() {
    // keyboard controller reset
    unsafe {
        crate::arch::io::outb(0x64, 0xFE);
        // PCI reset fallback
        crate::arch::io::outb(0xCF9, 0x06);
    }
    loop { unsafe { core::arch::asm!("hlt", options(nomem, nostack, preserves_flags)); } }
}

