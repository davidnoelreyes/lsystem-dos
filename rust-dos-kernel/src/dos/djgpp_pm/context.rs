//! Contexto de ejecución DJGPP PM (aislado).

#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
pub struct DpmiRegs {
    pub edi:u32, pub esi:u32, pub ebp:u32, pub reserved:u32,
    pub ebx:u32, pub edx:u32, pub ecx:u32, pub eax:u32,
    pub flags:u16, pub es:u16, pub ds:u16, pub fs:u16, pub gs:u16,
    pub ip:u16, pub cs:u16, pub sp:u16, pub ss:u16,
}

pub struct DjgppPmContext {
    pub active: bool,
    pub entry: u32,
    pub image_base: u32,
    pub image_size: u32,
    pub transfer_buffer_seg: u16,
    pub transfer_buffer_off: u16,
    pub transfer_buffer_size: u32,
    pub stack_top: u32,
    pub regs: DpmiRegs,
}

impl DjgppPmContext {
    pub const fn new() -> Self {
        Self { active:false, entry:0, image_base:0, image_size:0, transfer_buffer_seg:0x9000, transfer_buffer_off:0, transfer_buffer_size:32*1024, stack_top:0, regs: DpmiRegs { edi:0,esi:0,ebp:0,reserved:0,ebx:0,edx:0,ecx:0,eax:0,flags:0x202,es:0,ds:0,fs:0,gs:0,ip:0,cs:0,sp:0,ss:0 } }
    }
}

#[repr(C, packed)]
#[derive(Clone, Copy, Default)]
struct GdtEntry { limit_lo:u16, base_lo:u16, base_mid:u8, access:u8, gran:u8, base_hi:u8 }

#[repr(C, packed)]
#[derive(Clone, Copy, Default)]
struct Tss64 {
    _r0:u32,
    rsp0:u64,
    rsp1:u64,
    rsp2:u64,
    _r1:u64,
    ist1:u64, ist2:u64, ist3:u64, ist4:u64, ist5:u64, ist6:u64, ist7:u64,
    _r2:u64, _r3:u16,
    iomap:u16,
}

static mut PM_GDT: [GdtEntry; 8] = [GdtEntry{limit_lo:0,base_lo:0,base_mid:0,access:0,gran:0,base_hi:0}; 8];
static mut PM_TSS: Tss64 = Tss64{_r0:0,rsp0:0,rsp1:0,rsp2:0,_r1:0,ist1:0,ist2:0,ist3:0,ist4:0,ist5:0,ist6:0,ist7:0,_r2:0,_r3:0,iomap:104};

fn gdt_entry(base:u32, limit:u32, access:u8, gran:u8) -> GdtEntry {
    GdtEntry {
        limit_lo: (limit & 0xFFFF) as u16,
        base_lo: (base & 0xFFFF) as u16,
        base_mid: ((base >> 16) & 0xFF) as u8,
        access,
        gran: (((limit >> 16) & 0x0F) as u8) | (gran & 0xF0),
        base_hi: ((base >> 24) & 0xFF) as u8,
    }
}

/// Configura GDT/TSS mínimos para Ring3/compat (aislado; no se carga globalmente salvo uso PM).
pub fn setup_pm_gdt_tss(ring0_stack_top: u32) {
    unsafe {
        PM_GDT[0] = GdtEntry::default();
        // 0x08 kernel code 64
        PM_GDT[1] = gdt_entry(0, 0xFFFFF, 0x9A, 0xA0);
        // 0x10 kernel data
        PM_GDT[2] = gdt_entry(0, 0xFFFFF, 0x92, 0xC0);
        // 0x1B user code 32 (compat/Ring3) DPL=3
        PM_GDT[3] = gdt_entry(0, 0xFFFFF, 0xFA, 0xCF);
        // 0x23 user data 32 Ring3
        PM_GDT[4] = gdt_entry(0, 0xFFFFF, 0xF2, 0xCF);
        // 0x28 TSS low (placeholder base/limit filled at load time)
        PM_GDT[5] = GdtEntry::default();
        PM_GDT[6] = GdtEntry::default();
        PM_TSS.rsp0 = ring0_stack_top as u64;
        PM_TSS.iomap = core::mem::size_of::<Tss64>() as u16;
    }
}

pub unsafe fn pm_gdt_ptr() -> (u16, u64) {
    let base = core::ptr::addr_of!(PM_GDT) as u64;
    let limit = (core::mem::size_of_val(&PM_GDT) - 1) as u16;
    (limit, base)
}

/// Intenta entrar a Ring3 (compat 32-bit). Seguro: no salta si no hay trampolín compat.
pub fn enter_ring3(entry_eip: u32, user_esp: u32) -> Result<(), &'static str> {
    // En long mode x86_64 se requiere segmento compat + trampolín; no ejecutar iretq directo a 32-bit.
    // Validamos precondiciones reales.
    if entry_eip == 0 || user_esp == 0 { return Err("entry/stack invalido"); }
    let (_limit, _base) = unsafe { pm_gdt_ptr() };
    // TSS.ESP0 ya configurado por setup_pm_gdt_tss.
    // Entrada real pendiente: trampoline a compat mode + iretq con CS/SS Ring3.
    Err("requiere trampoline compat-mode (x86_64->32bit Ring3)")
}

#[repr(C, packed)]
struct GdtPtr64 { limit: u16, base: u64 }
#[repr(C, packed)]
#[derive(Clone, Copy)]
struct GdtEntry64 { limit_lo:u16, base_lo:u16, base_mid:u8, access:u8, gran:u8, base_hi:u8 }
#[repr(C, packed)]
#[derive(Clone, Copy, Default)]
struct Tss64Long {
    _r0:u32,
    rsp0:u64, rsp1:u64, rsp2:u64,
    _r1:u64,
    ist1:u64, ist2:u64, ist3:u64, ist4:u64, ist5:u64, ist6:u64, ist7:u64,
    _r2:u64, _r3:u16,
    iomap:u16,
}

pub static mut PM_GDT64: [u64; 16] = [0; 16]; // null, kcode, kdata, ucode32, udata32, tss_low, tss_high, ldt

/// LDT de cliente DPMI: 128 descriptores de 8 bytes.
/// Vive en 0x800000 (identidad de 16 MB): el descriptor LDT solo admite base de 32 bits.
pub const LDT_ENTRIES: usize = 128;
const LDT_PHYS: usize = 0x0080_0000;
static mut LDT_USED: [bool; LDT_ENTRIES] = [false; LDT_ENTRIES];

fn ldt_slot(i: usize) -> *mut u64 { (LDT_PHYS + i * 8) as *mut u64 }
unsafe fn ldt_read(i: usize) -> u64 { core::ptr::read_volatile(ldt_slot(i)) }
unsafe fn ldt_write(i: usize, v: u64) { core::ptr::write_volatile(ldt_slot(i), v) }

/// Selector de cliente DPMI para un indice del LDT (RPL 3, TI=1).
pub fn ldt_selector(index: usize) -> u16 { ((index as u16) << 3) | 7 }

fn ldt_index(sel: u16) -> Option<usize> {
    if sel & 4 == 0 { return None; }
    let i = (sel >> 3) as usize;
    if i < LDT_ENTRIES { Some(i) } else { None }
}

/// Reserva un descriptor en el LDT con base/limite/access dados.
pub fn ldt_alloc(base: u32, limit: u32, access: u8, flags: u8) -> Option<u16> {
    unsafe {
        for i in 8..LDT_ENTRIES { // 0..7 reservados para el sistema
            if !LDT_USED[i] {
                LDT_USED[i] = true;
                ldt_write(i, make_gdt(base, limit, access, flags));
                return Some(ldt_selector(i));
            }
        }
    }
    None
}

pub fn ldt_free(sel: u16) {
    if let Some(i) = ldt_index(sel) { unsafe { LDT_USED[i] = false; ldt_write(i, 0); } }
}

pub fn ldt_base(sel: u16) -> Option<u32> {
    let i = ldt_index(sel)?;
    unsafe {
        if !LDT_USED[i] { return None; }
        let d = ldt_read(i);
        Some((((d >> 16) & 0xFFFF) as u32) | ((((d >> 32) & 0xFF) as u32) << 16) | ((((d >> 56) & 0xFF) as u32) << 24))
    }
}

pub fn ldt_set_base(sel: u16, base: u32) -> bool {
    if let Some(i) = ldt_index(sel) { unsafe {
        if !LDT_USED[i] { return false; }
        let mut d = ldt_read(i);
        d = (d & !0x0000_FFFF_0000_0000) | (((base as u64) & 0xFFFF) << 16);
        d = (d & !0x0000_0000_FF00_0000) | ((((base as u64) >> 16) & 0xFF) << 32);
        d = (d & !0xFF00_0000_0000_0000) | ((((base as u64) >> 24) & 0xFF) << 56);
        ldt_write(i, d);
        return true;
    } }
    false
}

pub fn ldt_set_limit(sel: u16, limit: u32) -> bool {
    if let Some(i) = ldt_index(sel) { unsafe {
        if !LDT_USED[i] { return false; }
        let mut d = ldt_read(i);
        d = (d & !0x0000_0000_0000_FFFF) | ((limit as u64) & 0xFFFF);
        d = (d & !0x000F_0000_0000_0000) | ((((limit as u64) >> 16) & 0xF) << 48);
        ldt_write(i, d);
        return true;
    } }
    false
}

pub fn ldt_set_access(sel: u16, access: u8) -> bool {
    if let Some(i) = ldt_index(sel) { unsafe {
        if !LDT_USED[i] { return false; }
        let d = ldt_read(i);
        ldt_write(i, (d & !0x0000_FF00_0000_0000) | ((access as u64) << 40));
        return true;
    } }
    false
}

pub fn ldt_get(sel: u16) -> Option<u64> {
    let i = ldt_index(sel)?;
    unsafe { if LDT_USED[i] { Some(ldt_read(i)) } else { None } }
}
pub fn debug_dump_gdt() {
    let mut s = crate::arch::serial::SerialPort::com1();
    unsafe {
        for i in 0..8 { let _ = core::fmt::Write::write_fmt(&mut s, format_args!("[DJGPP] GDT[{}]=0x{:016X}\n", i, PM_GDT64[i])); }
        let rsp0 = core::ptr::read_unaligned(core::ptr::addr_of!(PM_TSS64.rsp0));
        let iomap = core::ptr::read_unaligned(core::ptr::addr_of!(PM_TSS64.iomap));
        let _ = core::fmt::Write::write_fmt(&mut s, format_args!("[DJGPP] TSS.rsp0=0x{:X} iomap={}\n", rsp0, iomap));
    }
}
static mut PM_TSS64: Tss64Long = Tss64Long{_r0:0,rsp0:0,rsp1:0,rsp2:0,_r1:0,ist1:0,ist2:0,ist3:0,ist4:0,ist5:0,ist6:0,ist7:0,_r2:0,_r3:0,iomap:104};
static mut PM_R0_STACK: [u8; 65536] = [0; 65536];

fn make_gdt(base:u32, limit:u32, access:u8, flags:u8) -> u64 {
    let mut v: u64 = 0;
    v |= (limit as u64) & 0xFFFF;
    v |= ((base as u64) & 0xFFFF) << 16;
    v |= (((base as u64) >> 16) & 0xFF) << 32;
    v |= (access as u64) << 40;
    v |= (((limit as u64) >> 16) & 0xF) << 48;
    v |= ((flags as u64) & 0xF) << 52;
    v |= (((base as u64) >> 24) & 0xFF) << 56;
    v
}

/// Carga GDT con segmentos compat 32-bit Ring3 + TSS64 y carga TR.
pub unsafe fn load_pm_gdt_tss() {
    // null
    PM_GDT64[0] = 0;
    // 0x08 kernel code 64
    PM_GDT64[1] = 0x00AF9A000000FFFF;
    // 0x10 kernel data
    PM_GDT64[2] = 0x00CF92000000FFFF;
    // 0x1B user code 32 compat (DPL=3, L=0, D=1, G=1) base=0 (compat mode ignora base)
    PM_GDT64[3] = make_gdt(0x0000_0000, 0xFFFFF, 0xFA, 0xC);
    // 0x23 user data 32 (DPL=3) base=0
    PM_GDT64[4] = make_gdt(0x0000_0000, 0xFFFFF, 0xF2, 0xC);
    // TSS64 descriptor at 0x28 (16 bytes)
    let tss_base = core::ptr::addr_of!(PM_TSS64) as u64;
    let tss_limit = (core::mem::size_of::<Tss64Long>() - 1) as u32;
    let mut tss_lo: u64 = 0;
    tss_lo |= (tss_limit as u64) & 0xFFFF;
    tss_lo |= (tss_base & 0xFFFF) << 16;
    tss_lo |= ((tss_base >> 16) & 0xFF) << 32;
    tss_lo |= (0x89u64) << 40; // present, type=available 64-bit TSS
    tss_lo |= (((tss_limit as u64) >> 16) & 0xF) << 48;
    tss_lo |= ((tss_base >> 24) & 0xFF) << 56;
    let tss_hi: u64 = (tss_base >> 32) & 0xFFFF_FFFF;
    PM_GDT64[5] = tss_lo;
    PM_GDT64[6] = tss_hi;
    // LDT en 0x38
    PM_GDT64[8] = make_gdt(LDT_PHYS as u32, (LDT_ENTRIES * 8 - 1) as u32, 0x82, 0x0);

    let rsp0 = (core::ptr::addr_of!(PM_R0_STACK) as u64) + (PM_R0_STACK.len() as u64) - 16;
    PM_TSS64.rsp0 = rsp0;
    PM_TSS64.iomap = core::mem::size_of::<Tss64Long>() as u16;

    let gdt_ptr = GdtPtr64 {
        limit: (core::mem::size_of_val(&PM_GDT64) - 1) as u16,
        base: core::ptr::addr_of!(PM_GDT64) as u64,
    };
    core::arch::asm!("lgdt [{}]", in(reg) &gdt_ptr, options(readonly, nostack, preserves_flags));
    // reload CS then data segments
    core::arch::asm!(
        "push 0x08",
        "lea rax, [rip + 2f]",
        "push rax",
        "retfq",
        "2:",
        "mov ax, 0x10",
        "mov ds, ax",
        "mov es, ax",
        "mov ss, ax",
        "mov ax, 0x28",
        "ltr ax",
        "mov ax, 0x40",
        "lldt ax",
        out("rax") _,
        options(preserves_flags)
    );
}

/// Salto real a Ring3 compatibility mode (32-bit) via iretq.
/// Solo llamar en modo djgpp_pm, con memoria mapeada y TSS cargado.
pub unsafe fn enter_ring3_compat(entry_eip: u32, user_esp: u32) -> ! {
    let user_cs: u64 = 0x1B; // selector 0x18 | RPL3
    let user_ds: u64 = 0x23; // selector 0x20 | RPL3
    // Usar NULL para DS/ES/FS/GS antes de iretq (evita #GP por carga en Ring0).
    // SS se carga desde el frame iretq. Ring3 crt0 configurará sus segmentos.
    core::arch::asm!(
        "xor eax, eax",
        "mov ds, ax",
        "mov es, ax",
        "mov fs, ax",
        "mov gs, ax",
        "push {ss}",
        "push {rspv}",
        "pushfq",
        "or qword ptr [rsp], 0x3202", // IF=1 + IOPL=3
        "push {cs}",
        "push {ripv}",
        "iretq",
        ss = in(reg) user_ds,
        rspv = in(reg) user_esp as u64,
        cs = in(reg) user_cs,
        ripv = in(reg) entry_eip as u64,
        out("rax") _,
    );
    loop { core::arch::asm!("hlt", options(nomem, nostack, preserves_flags)); }
}
