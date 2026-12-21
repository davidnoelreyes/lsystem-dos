//! Despacho de IRQs de hardware (Hito 3).

use super::pic;
use super::pit;
use crate::drivers::ps2;
use crate::arch::serial::SerialPort;
use core::fmt::Write;

#[no_mangle]
pub extern "C" fn rust_irq_handler(irq: u64) {
    match irq as u8 {
        0 => {
            pit::tick();
            pic::eoi(0);
        }
        1 => {
            ps2::handle_keyboard_irq();
            pic::eoi(1);
        }
        12 => {
            ps2::handle_mouse_irq();
            pic::eoi(12);
        }
        n => {
            pic::eoi(n);
        }
    }
}

#[repr(C)]
pub struct ExcFrame {
    pub r11:u64,pub_r10:u64,pub_r9:u64,pub_r8:u64,pub_rbp:u64,pub_rdi:u64,pub_rsi:u64,pub_rdx:u64,pub_rcx:u64,pub_rbx:u64,pub_rax:u64,
}

#[no_mangle]
pub extern "C" fn rust_exception_handler(vector: u64, frame_ptr: u64) {
    let mut serial = SerialPort::com1();
    let mut cr2: u64 = 0;
    unsafe { core::arch::asm!("mov {}, cr2", out(reg) cr2, options(nomem, nostack, preserves_flags)); }
    let has_err = matches!(vector, 8|10|11|12|13|14|17|21|29|30);
    let base = frame_ptr as *const u64;
    unsafe {
        // base points to r11 (last pushed). Layout: r11,r10,r9,r8,rbp,rdi,rsi,rdx,rcx,rbx,rax, [err], rip,cs,rflags,rsp,ss
        let err = if has_err { core::ptr::read(base.add(11)) } else { 0 };
        let i = if has_err { 12 } else { 11 };
        let rip = core::ptr::read(base.add(i));
        let cs  = core::ptr::read(base.add(i+1));
        let rflags = core::ptr::read(base.add(i+2));
        let rsp = core::ptr::read(base.add(i+3));
        let ss  = core::ptr::read(base.add(i+4));
        let rax = core::ptr::read(base.add(10));
        let rbx = core::ptr::read(base.add(9));
        let rcx = core::ptr::read(base.add(8));
        let rdx = core::ptr::read(base.add(7));
        let rsi = core::ptr::read(base.add(6));
        let rdi = core::ptr::read(base.add(5));
        let rbp = core::ptr::read(base.add(4));
        let _ = writeln!(serial, "[EXC] CPU exception vector={} err=0x{:X} cr2=0x{:X}", vector, err, cr2);
        let _ = writeln!(serial, "[EXC] RIP=0x{:X} CS=0x{:X} RFLAGS=0x{:X} RSP=0x{:X} SS=0x{:X}", rip, cs, rflags, rsp, ss);
        let _ = writeln!(serial, "[EXC] RAX=0x{:X} RBX=0x{:X} RCX=0x{:X} RDX=0x{:X} RSI=0x{:X} RDI=0x{:X} RBP=0x{:X}", rax,rbx,rcx,rdx,rsi,rdi,rbp);
        // dump 16 bytes at RIP (careful if RIP==0)
        let _ = write!(serial, "[EXC] bytes@RIP:");
        for j in 0..16u64 { let b = core::ptr::read_volatile((rip + j) as *const u8); let _ = write!(serial, " {:02X}", b); }
        let _ = writeln!(serial, "");
    }
    loop {
        unsafe { core::arch::asm!("cli; hlt", options(nomem, nostack)); }
    }
}
