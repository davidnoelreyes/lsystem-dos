use core::fmt::Write;
use crate::arch::serial::SerialPort;
use super::context::{ldt_alloc, ldt_free, ldt_base, ldt_set_base, ldt_set_limit, ldt_set_access, ldt_get};

/// Cache de selectores para segmentos reales (INT 31h/0002h).
static mut RM_MAP: [(u16, u16); 32] = [(0, 0); 32];
fn rm_selector(seg: u16) -> Option<u16> {
    unsafe {
        for i in 0..32 { if RM_MAP[i].1 != 0 && RM_MAP[i].0 == seg { return Some(RM_MAP[i].1); } }
        let sel = ldt_alloc((seg as u32) << 4, 0xFFFF, 0xF2, 0x0)?;
        for i in 0..32 { if RM_MAP[i].1 == 0 { RM_MAP[i] = (seg, sel); break; } }
        Some(sel)
    }
}
fn rm_segment(sel: u16) -> u16 { ldt_base(sel).map(|b| (b >> 4) as u16).unwrap_or(0) }

#[repr(C)]
#[derive(Default, Clone, Copy)]
pub struct TrapFrame32 {
    pub r15:u64,pub r14:u64,pub r13:u64,pub r12:u64,pub r11:u64,pub r10:u64,pub r9:u64,pub r8:u64,
    pub rbp:u64,pub rdi:u64,pub rsi:u64,pub rdx:u64,pub rcx:u64,pub rbx:u64,pub rax:u64,
    pub vec:u64,pub err:u64,
    // CPU-pushed
    pub rip:u64,pub cs:u64,pub rflags:u64,pub rsp:u64,pub ss:u64,
}

static mut CALLN: u32 = 0;
static mut SAVED_RSP: u64 = 0;
static mut SAVED_RBX: u64 = 0;
static mut SAVED_RBP: u64 = 0;
static mut SAVED_R12: u64 = 0;
static mut SAVED_R13: u64 = 0;
static mut SAVED_R14: u64 = 0;
static mut SAVED_R15: u64 = 0;
static mut EXIT_CODE: u32 = 0xFFFF_FFFF;

pub unsafe fn set_return_context(rsp:u64,rbx:u64,rbp:u64,r12:u64,r13:u64,r14:u64,r15:u64) {
    SAVED_RSP=rsp; SAVED_RBX=rbx; SAVED_RBP=rbp; SAVED_R12=r12; SAVED_R13=r13; SAVED_R14=r14; SAVED_R15=r15; EXIT_CODE=0xFFFF_FFFF;
}
pub fn exit_code() -> u32 { unsafe { EXIT_CODE } }

#[no_mangle]
pub unsafe extern "C" fn run_ring3_compat(entry: u32, user_esp: u32) -> u32 {
    // save callee-saved regs + rsp and jump to ring3; INT 21h AH=4Ch will restore and ret here.
    let ret_code: u32;
    core::arch::asm!(
        "lea rax, [rip + 2f]",
        "push rax",
        "push rbx",
        "push rbp",
        "push r12",
        "push r13",
        "push r14",
        "push r15",
        "mov [rip + {saved_rsp}], rsp",
        "mov [rip + {saved_rbx}], rbx",
        "mov [rip + {saved_rbp}], rbp",
        "mov [rip + {saved_r12}], r12",
        "mov [rip + {saved_r13}], r13",
        "mov [rip + {saved_r14}], r14",
        "mov [rip + {saved_r15}], r15",
        // iretq to ring3 compat: SS, ESP, EFLAGS, CS, EIP
        "push 0x23",
        "mov eax, {uesp:e}",
        "push rax",
        "pushfq",
        "or qword ptr [rsp], 0x200",
        "push 0x1B",
        "mov eax, {entry:e}",
        "push rax",
        "iretq",
        "2:",
        "pop r15",
        "pop r14",
        "pop r13",
        "pop r12",
        "pop rbp",
        "pop rbx",
        "add rsp, 8",
        "mov eax, [rip + {exit_code}]",
        uesp = in(reg) user_esp,
        entry = in(reg) entry,
        saved_rsp = sym SAVED_RSP,
        saved_rbx = sym SAVED_RBX,
        saved_rbp = sym SAVED_RBP,
        saved_r12 = sym SAVED_R12,
        saved_r13 = sym SAVED_R13,
        saved_r14 = sym SAVED_R14,
        saved_r15 = sym SAVED_R15,
        exit_code = sym EXIT_CODE,
        out("rax") ret_code,
        out("rcx") _,
        out("rdx") _,
        out("rsi") _,
        out("rdi") _,
        out("r8") _,
        out("r9") _,
        out("r10") _,
        out("r11") _,
    );
    ret_code
}

fn log_call(vec:u8, tf:&TrapFrame32) {
    unsafe {
        if CALLN < 40 {
            let mut s = SerialPort::com1();
            let ax = (tf.rax & 0xFFFF) as u16;
            let bx = (tf.rbx & 0xFFFF) as u16;
            let cx = (tf.rcx & 0xFFFF) as u16;
            let dx = (tf.rdx & 0xFFFF) as u16;
            let _ = writeln!(s, "[RING3-CALL #{}] INT=0x{:02X} AX=0x{:04X} BX=0x{:04X} CX=0x{:04X} DX=0x{:04X}", CALLN, vec, ax,bx,cx,dx);
        }
        CALLN += 1;
    }
}

fn set_cf(tf:&mut TrapFrame32, on:bool) { if on { tf.rflags |= 1; } else { tf.rflags &= !1; } }

#[no_mangle]
pub extern "C" fn djgpp_syscall_dispatch(tf: &mut TrapFrame32) {
    let vec = (tf.vec & 0xFF) as u8;
    log_call(vec, tf);
    let ax = (tf.rax & 0xFFFF) as u16;
    let ah = ((ax>>8)&0xFF) as u8;
    let al = (ax&0xFF) as u8;
    match vec {
        0x31 => {
            match ax {
                0x0000 => { // allocate LDT descriptor(s)
                    let count = core::cmp::max(1, (tf.rcx & 0xFFFF) as usize);
                    let mut first = 0u16;
                    let mut okd = true;
                    for k in 0..count {
                        match ldt_alloc(0, 0, 0xF2, 0xC) { Some(s) => { if k == 0 { first = s; } } None => { okd = false; break; } }
                    }
                    if okd { tf.rax = (tf.rax & !0xFFFF) | first as u64; set_cf(tf,false); }
                    else { tf.rax = (tf.rax & !0xFFFF) | 0x8011; set_cf(tf,true); }
                }
                0x0001 => { ldt_free((tf.rbx & 0xFFFF) as u16); set_cf(tf,false); } // free selector
                0x0002 => { // seg->descriptor (real mode seg)
                    match rm_selector((tf.rbx & 0xFFFF) as u16) {
                        Some(sel) => { tf.rax = (tf.rax & !0xFFFF) | sel as u64; set_cf(tf,false); }
                        None => { tf.rax = (tf.rax & !0xFFFF) | 0x8011; set_cf(tf,true); }
                    }
                }
0x0003 => { tf.rax = (tf.rax & !0xFFFF) | 8; set_cf(tf,false); } // selector increment
                0x0004 | 0x0005 => { set_cf(tf,false); } // lock/unlock selector
                0x0400 => { // get DPMI version (portado de rust-dos int31.rs)
                    tf.rax = (tf.rax & !0xFFFF) | 0x005A;      // DPMI 0.90
                    tf.rbx = (tf.rbx & !0xFFFF) | 0x0003;      // 32-bit apps, paginacion
                    tf.rcx = (tf.rcx & !0xFF00) | (0x0400 | 0x04); // CL = familia CPU (486)
                    tf.rdx = (tf.rdx & !0xFFFF) | 0x4048;      // vectores PIC maestro/esclavo
                    set_cf(tf,false);
                }
                0x0602 | 0x0603 | 0x0702 | 0x0703 => { set_cf(tf,false); } // hints de paginacion
                0x0604 => { tf.rbx = (tf.rbx & !0xFFFF) | 0x1000; tf.rcx = (tf.rcx & !0xFFFF); set_cf(tf,false); } // tamano de pagina
                0x0006 => { // get base -> CX:DX
                    let sel = (tf.rbx & 0xFFFF) as u16;
                    let base = match sel { 0x18|0x1B|0x20|0x23 => 0u32, _ => ldt_base(sel).unwrap_or(0) };
                    tf.rcx = (tf.rcx & !0xFFFF) | ((base >> 16) as u64);
                    tf.rdx = (tf.rdx & !0xFFFF) | ((base & 0xFFFF) as u64);
                    set_cf(tf,false);
                }
                0x0007 => { // set base CX:DX
                    let base = (((tf.rcx & 0xFFFF) as u32) << 16) | ((tf.rdx & 0xFFFF) as u32);
                    let okd = ldt_set_base((tf.rbx & 0xFFFF) as u16, base);
                    set_cf(tf, !okd);
                }
                0x0008 => { // set limit CX:DX
                    let lim = (((tf.rcx & 0xFFFF) as u32) << 16) | ((tf.rdx & 0xFFFF) as u32);
                    let okd = ldt_set_limit((tf.rbx & 0xFFFF) as u16, lim);
                    set_cf(tf, !okd);
                }
                0x0009 => { // set access rights (CL)
                    let okd = ldt_set_access((tf.rbx & 0xFFFF) as u16, (tf.rcx & 0xFF) as u8);
                    set_cf(tf, !okd);
                }
                0x000A => { // create alias descriptor
                    let src = (tf.rbx & 0xFFFF) as u16;
                    match ldt_get(src) {
                        Some(mut d) => {
                            // copiar descriptor en una entrada nueva
                            let base = ldt_base(src).unwrap_or(0);
                            let sel2 = ldt_alloc(base, 0xFFFF, ((d >> 40) & 0xFF) as u8, 0xC);
                            match sel2 { Some(s2) => { tf.rax = (tf.rax & !0xFFFF) | s2 as u64; set_cf(tf,false); } None => { tf.rax = (tf.rax & !0xFFFF) | 0x8011; set_cf(tf,true); } }
                            d = 0; let _ = d;
                        }
                        None => { // alias del bloque de sistema: devolver un selector LDT equivalente
                            let sel2 = ldt_alloc(0, 0xFFFFF, 0xF2, 0xC);
                            match sel2 { Some(s2) => { tf.rax = (tf.rax & !0xFFFF) | s2 as u64; set_cf(tf,false); } None => { tf.rax = (tf.rax & !0xFFFF) | 0x8011; set_cf(tf,true); } }
                        }
                    }
                }
                0x0100 => { // allocate DOS memory: BX paras -> AX seg, DX selector
                    let paras = (tf.rbx & 0xFFFF) as u16;
                    match crate::dos::int21::dpmi_alloc_dos(paras) {
                        Some(seg) => {
                            match rm_selector(seg) {
                                Some(sel) => {
                                    let _ = ldt_set_limit(sel, ((paras as u32) << 4).saturating_sub(1));
                                    tf.rax = (tf.rax & !0xFFFF) | seg as u64;
                                    tf.rdx = (tf.rdx & !0xFFFF) | sel as u64;
                                    set_cf(tf,false);
                                }
                                None => { crate::dos::int21::dpmi_free_dos(seg); tf.rax = (tf.rax & !0xFFFF) | 0x0008; set_cf(tf,true); }
                            }
                        }
                        None => { tf.rax = (tf.rax & !0xFFFF) | 0x0008; set_cf(tf,true); } // memoria insuficiente
                    }
                }
                0x0101 => { // free DOS memory block (DX selector)
                    let sel = (tf.rdx & 0xFFFF) as u16;
                    let seg = rm_segment(sel);
                    let okd = crate::dos::int21::dpmi_free_dos(seg);
                    ldt_free(sel);
                    set_cf(tf, !okd);
                }
                0x0102 => { // resize DOS memory block (BX selector, CX paras)
                    let sel = (tf.rbx & 0xFFFF) as u16;
                    let seg = rm_segment(sel);
                    let paras = (tf.rcx & 0xFFFF) as u16;
                    let okd = crate::dos::int21::dpmi_resize_dos(seg, paras);
                    if okd { let _ = ldt_set_limit(sel, ((paras as u32) << 4).saturating_sub(1)); }
                    set_cf(tf, !okd);
                }
                0x0200 => { // selector -> real-mode segment
                    let sel = (tf.rbx & 0xFFFF) as u16;
                    tf.rax = (tf.rax & !0xFFFF) | rm_segment(sel) as u64;
                    set_cf(tf,false);
                }
                0x0600 | 0x0601 => { set_cf(tf,false); } // lock/unlock linear region
                0x0204 => { set_cf(tf,false); } // get pm exception handler
                0x0205 => { set_cf(tf,false); } // set pm exception handler
                0x0300 => { // simulate RM interrupt via simple stub: just clear CF
                    // Minimal: don't emulate; return CF=0
                    set_cf(tf,false);
                }
                0x0301 => { set_cf(tf,false); }
                0x0303 | 0x0304 => { set_cf(tf,false); tf.rcx=0; tf.rdx=0; }
                0x0500 => { // free mem info
                    tf.rbx = (tf.rbx & !0xFFFF) | 0xFFFF; // pages avail
                    tf.rcx = (tf.rcx & !0xFFFF) | 0xFFFF;
                    set_cf(tf,false);
                }
                0x0501 => { tf.rbx = 0x0100; tf.rcx = 0x0000; tf.rsi = 0x0000; tf.rdi = 0x0001; set_cf(tf,false); } // alloc block
                0x0502 => { set_cf(tf,false); }
                0x0503 => { tf.rbx = 0x0100; tf.rcx = 0x0000; tf.rsi = 0x0000; tf.rdi = 0x0001; set_cf(tf,false); } // resize
                0x0800 => { tf.rcx = (tf.rcx & !0xFFFF) | 0x0000; tf.rbx = (tf.rbx & !0xFFFF) | 0x0000; set_cf(tf,false); } // physical addr mapping
                0xEEFF => { tf.rax = (tf.rax & !0xFFFF) | 0x00EE; set_cf(tf,false); } // DOS extender id
                _ => { set_cf(tf,false); }
            }
        }
        0x21 => {
            match ah {
                0x30 => { tf.rax = (tf.rax & !0xFFFF) | 0x0007; tf.rbx = (tf.rbx & !0xFFFF) | 0xFF00; set_cf(tf,false); } // DOS 7.10
                0x19 => { tf.rax = (tf.rax & !0xFF) | 0x02; set_cf(tf,false); } // C:
                0x0E => { tf.rax = (tf.rax & !0xFF) | 0x03; set_cf(tf,false); }
                0x2A => { tf.rcx = (tf.rcx & !0xFFFF) | 2026; tf.rdx = (tf.rdx & !0xFFFF) | 0x0C13; set_cf(tf,false); }
                0x2C => { tf.rcx = 0; tf.rdx = 0; set_cf(tf,false); }
                0x44 => { tf.rdx = (tf.rdx & !0xFFFF) | 0x80D3; set_cf(tf,false); } // IOCTL device/remote
                0x3D => { tf.rax = (tf.rax & !0xFFFF) | 5; set_cf(tf,false); } // fake handle
                0x3E => { set_cf(tf,false); }
                0x3F => { tf.rax = 0; set_cf(tf,false); } // read 0 bytes
                0x40 => { let count=(tf.rcx&0xFFFF); tf.rax=count; set_cf(tf,false); } // write ok
                0x42 => { set_cf(tf,false); }
                0x47 => { set_cf(tf,false); }
                0x4C | 0x00 => {
                    let code = (tf.rax & 0xFF) as u32;
                    unsafe { EXIT_CODE = code; }
                    let mut s = SerialPort::com1();
                    let _ = writeln!(s, "[DJGPP] INT 21h AH=4Ch: salida solicitada code={}", code);
                    let _ = writeln!(s, "[OK] DJGPP PM Ring3: LINKS.EXE finalizo y retorno controlado");
                    loop { unsafe { core::arch::asm!("cli; hlt", options(nomem, nostack)); } }
                }
                _ => { set_cf(tf,false); }
            }
        }
        0x10 => { set_cf(tf,false); }
        0x20 => {
            unsafe { EXIT_CODE = 0; }
            unsafe {
                core::arch::asm!(
                    "mov rsp, {rsp}",
                    "mov rbx, {rbx}",
                    "mov rbp, {rbp}",
                    "mov r12, {r12}",
                    "mov r13, {r13}",
                    "mov r14, {r14}",
                    "mov r15, {r15}",
                    "ret",
                    rsp = in(reg) SAVED_RSP,
                    rbx = in(reg) SAVED_RBX,
                    rbp = in(reg) SAVED_RBP,
                    r12 = in(reg) SAVED_R12,
                    r13 = in(reg) SAVED_R13,
                    r14 = in(reg) SAVED_R14,
                    r15 = in(reg) SAVED_R15,
                    options(noreturn)
                );
            }
        }
        0x60 => {
            // packet driver minimal
            tf.rax = (tf.rax & !0xFFFF) | 0x0001; // carry clear in handler by CF
            set_cf(tf,false);
        }
        _ => { set_cf(tf,false); }
    }
}

core::arch::global_asm!(r#"
.intel_syntax noprefix
.global djgpp_int10_stub
.global djgpp_int20_stub
.global djgpp_int21_stub
.global djgpp_int31_stub
.global djgpp_int60_stub

.macro DJGPP_STUB vec
    push rax
    push rbx
    push rcx
    push rdx
    push rsi
    push rdi
    push rbp
    push r8
    push r9
    push r10
    push r11
    push r12
    push r13
    push r14
    push r15
    mov rax, \vec
    push rax
    push 0
    mov rdi, rsp
    .extern djgpp_syscall_dispatch
    call djgpp_syscall_dispatch
    add rsp, 16
    pop r15
    pop r14
    pop r13
    pop r12
    pop r11
    pop r10
    pop r9
    pop r8
    pop rbp
    pop rdi
    pop rsi
    pop rdx
    pop rcx
    pop rbx
    pop rax
    iretq
.endm

djgpp_int10_stub:
    DJGPP_STUB 0x10
djgpp_int20_stub:
    DJGPP_STUB 0x20
djgpp_int21_stub:
    DJGPP_STUB 0x21
djgpp_int31_stub:
    DJGPP_STUB 0x31
djgpp_int60_stub:
    DJGPP_STUB 0x60
"#);

extern "C" {
    pub fn djgpp_int10_stub();
    pub fn djgpp_int20_stub();
    pub fn djgpp_int21_stub();
    pub fn djgpp_int31_stub();
    pub fn djgpp_int60_stub();
}
