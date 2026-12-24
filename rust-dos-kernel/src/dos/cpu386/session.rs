//! Sesión de ejecución 386 para LE/DOS4GW (no_std).

use super::exec386::CpuRunner;
use super::mem::MEM_SIZE;
use crate::arch::serial::SerialPort;
use core::fmt::Write;
use alloc::string::String;

pub struct LeSession {
    pub runner: CpuRunner,
    pub active: bool,
}

static mut SESSION: Option<LeSession> = None;

pub fn active() -> bool { unsafe { SESSION.as_ref().map(|s| s.active).unwrap_or(false) } }

pub fn start_le(exe: &[u8]) -> bool {
    let mut r = CpuRunner::new();
    // copiar imagen completa en baja memoria para acceso real-mode / PSP
    let copy_len = exe.len().min(0xA0000);
    r.mem.data[..copy_len].copy_from_slice(&exe[..copy_len]);

    if let Some(info) = super::super::le_loader::load_le(exe, &mut r) {
        let mut s = SerialPort::com1();
        let _ = writeln!(s, "[LE] sesion iniciada EIP={:08X} obj={} PE={}", r.cpu.eip, info.obj_count, r.cpu.pe() as u8);
        unsafe { SESSION = Some(LeSession { runner: r, active: true }); }
        return true;
    }
    false
}

/// Ejecuta un slice de instrucciones. Devuelve 0=corriendo,1=terminado,2=fault.
pub fn step_slice(steps: usize) -> u8 {
    unsafe {
        static mut TICKS: u32 = 0;
        let sess = match SESSION.as_mut() { Some(s) => s, None => return 1 };
        if !sess.active { return 1; }
        TICKS += 1;
        if TICKS <= 10 || TICKS % 200 == 0 {
            let mut sp = SerialPort::com1();
            let lin = sess.runner.cpu.cs.desc.base.wrapping_add(sess.runner.cpu.eip);
            let b0 = sess.runner.mem.read_u8(lin);
            let b1 = sess.runner.mem.read_u8(lin+1);
            let b2 = sess.runner.mem.read_u8(lin+2);
            let b3 = sess.runner.mem.read_u8(lin+3);
            let b4 = sess.runner.mem.read_u8(lin+4);
            let b5 = sess.runner.mem.read_u8(lin+5);
            let _ = writeln!(sp, "[LE] tick={} EIP={:08X} ESP={:08X} EAX={:08X} EBX={:08X} ECX={:08X} EDX={:08X} CS={:04X} base={:08X} PE={} B={:02X} {:02X} {:02X} {:02X} {:02X} {:02X}", TICKS, sess.runner.cpu.eip, sess.runner.cpu.esp, sess.runner.cpu.eax, sess.runner.cpu.ebx, sess.runner.cpu.ecx, sess.runner.cpu.edx, sess.runner.cpu.cs.sel, sess.runner.cpu.cs.desc.base, sess.runner.cpu.pe() as u8, b0,b1,b2,b3,b4,b5);
        }
        for _ in 0..steps {
            let int = sess.runner.step();
            if let Some(n) = int {
                handle_int(sess, n);
                if !sess.active { return 1; }
            }
            if sess.runner.cpu.halted || sess.runner.cpu.fault {
                let mut sp = SerialPort::com1();
                let _ = writeln!(sp, "[LE] fin halted={} fault={} EIP={:08X} EAX={:08X}", sess.runner.cpu.halted, sess.runner.cpu.fault, sess.runner.cpu.eip, sess.runner.cpu.eax);
                sess.active = false;
                return if sess.runner.cpu.fault { 2 } else { 1 };
            }
        }
        0
    }
}

fn handle_int(sess: &mut LeSession, n: u8) {
    match n {
        0x21 => handle_int21(sess),
        0x10 => { /* VGA BIOS - ignorar/aceptar */ }
        0x31 => handle_int31(&mut sess.runner),
        0x2F => handle_int2f(&mut sess.runner),
        0x33 => { sess.runner.cpu.eax = 0; }
        0x1A => { /* time */ }
        0x15 => { /* misc BIOS */ }
        _ => {
            static mut N: u32 = 0;
            unsafe { if N < 30 { let mut sp=SerialPort::com1(); let _=writeln!(sp, "[LE] INT {:02X} no manejada AX={:08X}", n, sess.runner.cpu.eax); N+=1; } }
        }
    }
}

fn handle_int21(sess: &mut LeSession) {
    let r = &mut sess.runner;
    let ah = ((r.cpu.eax >> 8) & 0xFF) as u8;
    match ah {
        0x4C => { // exit
            let mut sp=SerialPort::com1(); let _=writeln!(sp, "[LE] INT 21h AH=4Ch exit AL={:02X}", r.cpu.eax as u8);
            r.cpu.halted = true;
            // sess.active will be set by caller via halted flag
        }
        0x09 => { // print string $
            // DS:EDX pointer
            let addr = r.mem.linear(&r.cpu, 3, r.cpu.edx);
            let mut i=0u32;
            let mut sp=SerialPort::com1();
            let _=write!(sp, "[LE-DOS] ");
            while i < 1024 {
                let b=r.mem.read_u8(addr.wrapping_add(i));
                if b == b'$' { break; }
                { let ch=[b]; let _=core::fmt::Write::write_str(&mut sp, core::str::from_utf8(&ch).unwrap_or(".")); }
                i+=1;
            }
            let _=core::fmt::Write::write_str(&mut sp, "\n");
            r.cpu.eax = (r.cpu.eax & 0xFFFF_FF00) | 0x24;
        }
        0x3D => { // open file DS:EDX
            let addr = r.mem.linear(&r.cpu, 3, r.cpu.edx);
            let name = read_asciiz(&r.mem.data, addr);
            let mut sp=SerialPort::com1(); let _=writeln!(sp, "[LE] INT 21h AH=3Dh open '{}' ", name);
            // intentar abrir desde VFS/FAT
            let mut up = [0u8; 128]; let mut n=0usize;
            for b in name.bytes() { if n>=up.len()-1 {break;} up[n]=if b>=b'a'&&b<=b'z'{b-32}else{b}; n+=1; }
            match crate::dos::int21::read_file_path(&up[..n], &mut []) {
                Ok(_) => { r.cpu.eax = (r.cpu.eax & 0xFFFF_0000) | 5; r.cpu.set_cf(false); }
                Err(_) => { r.cpu.eax = (r.cpu.eax & 0xFFFF_0000) | 2; r.cpu.set_cf(true); }
            }
        }
        0x3F => { // read file
            let handle = (r.cpu.ebx & 0xFFFF) as u16;
            let count = (r.cpu.ecx & 0xFFFF) as usize;
            let addr = r.mem.linear(&r.cpu, 3, r.cpu.edx);
            // simplified: read from last opened context not tracked; return 0
            let mut sp=SerialPort::com1(); let _=writeln!(sp, "[LE] INT 21h AH=3Fh read h={} count={} dst={:08X}", handle, count, addr);
            r.cpu.eax = (r.cpu.eax & 0xFFFF_0000) | 0; r.cpu.set_cf(false);
        }
        0x40 => { // write
            let handle = (r.cpu.ebx & 0xFFFF) as u16;
            let count = (r.cpu.ecx & 0xFFFF) as usize;
            let addr = r.mem.linear(&r.cpu, 3, r.cpu.edx);
            if handle == 1 || handle == 2 {
                let mut sp=SerialPort::com1();
                for i in 0..count.min(256) { let b=r.mem.read_u8(addr.wrapping_add(i as u32)); { let ch=[b]; let _=core::fmt::Write::write_str(&mut sp, core::str::from_utf8(&ch).unwrap_or(".")); } }
            }
            r.cpu.eax = (r.cpu.eax & 0xFFFF_0000) | (count as u32 & 0xFFFF); r.cpu.set_cf(false);
        }
        0x30 => { r.cpu.eax = 0x0000_0005; } // DOS version 5.0
        0x35 => { // get int vector
            let int = (r.cpu.eax & 0xFF) as u32;
            let v = r.mem.read_u32(int*4);
            r.cpu.ebx = v & 0xFFFF;
            r.cpu.es.sel = ((v >> 16) & 0xFFFF) as u16;
        }
        0x25 => { /* set int vector - accept */ }
        0x44 => { // ioctl
            let al = (r.cpu.eax & 0xFF) as u8;
            if al == 0x00 { r.cpu.edx = 0x80D3; r.cpu.set_cf(false); } // char device
            else { r.cpu.set_cf(false); }
        }
        _ => {
            static mut N: u32 = 0;
            unsafe { if N < 40 { let mut sp=SerialPort::com1(); let _=writeln!(sp, "[LE] INT 21h AH={:02X} AX={:08X} no implementado", ah, r.cpu.eax); N+=1; } }
            r.cpu.set_cf(false);
        }
    }
}

fn handle_int31(r: &mut CpuRunner) {
    let ax = (r.cpu.eax & 0xFFFF) as u16;
    match ax {
        0x0000 => { // allocate LDT descriptor
            let count = (r.cpu.ecx & 0xFFFF) as u32;
            let base = 0x10u16; // simple fixed selector
            r.cpu.eax = (r.cpu.eax & 0xFFFF_0000) | (base as u32);
            r.cpu.set_cf(false);
            let mut sp=SerialPort::com1(); let _=writeln!(sp, "[LE] INT 31h 0000 alloc desc count={} -> {:04X}", count, base);
        }
        0x0007 => { // set segment base
            let sel = (r.cpu.ebx & 0xFFFF) as u16;
            let base = ((r.cpu.ecx & 0xFFFF) << 16) | (r.cpu.edx & 0xFFFF);
            let desc = super::regs::SegDesc { base, limit: 0xFFFFF, access: 0xF2, is_32: true };
            r.mem.write_descriptor(&r.cpu, sel, desc);
            r.cpu.set_cf(false);
            let mut sp=SerialPort::com1(); let _=writeln!(sp, "[LE] INT 31h 0007 set base sel={:04X} base={:08X}", sel, base);
        }
        0x0008 => { // set segment limit
            let sel = (r.cpu.ebx & 0xFFFF) as u16;
            let limit = ((r.cpu.ecx & 0xFFFF) << 16) | (r.cpu.edx & 0xFFFF);
            let mut desc = r.mem.read_descriptor(&r.cpu, sel).unwrap_or(super::regs::SegDesc::flat_data());
            desc.limit = limit; r.mem.write_descriptor(&r.cpu, sel, desc); r.cpu.set_cf(false);
        }
        0x0009 => { // set access rights
            let sel=(r.cpu.ebx&0xFFFF) as u16; let ar=((r.cpu.ecx>>8)&0xFF) as u8;
            let mut desc=r.mem.read_descriptor(&r.cpu, sel).unwrap_or(super::regs::SegDesc::flat_data());
            desc.access=ar; r.mem.write_descriptor(&r.cpu, sel, desc); r.cpu.set_cf(false);
        }
        0x0501 => { // allocate linear memory block
            let size = ((r.cpu.ebx & 0xFFFF) << 16) | (r.cpu.ecx & 0xFFFF);
            static mut NEXT: u32 = 0x0040_0000;
            let base = unsafe { NEXT };
            unsafe { NEXT = NEXT.wrapping_add((size + 0xFFF) & !0xFFF); }
            r.cpu.ebx = ((base >> 16) & 0xFFFF) as u32;
            r.cpu.ecx = (base & 0xFFFF) as u32;
            r.cpu.esi = 0; r.cpu.edi = 0;
            r.cpu.set_cf(false);
            let mut sp=SerialPort::com1(); let _=writeln!(sp, "[LE] INT 31h 0501 alloc linear size={:08X} -> base={:08X}", size, base);
        }
        0x0500 => { // get free memory info
            r.cpu.ebx = 0x00FF_FFFF; // free
            r.cpu.set_cf(false);
        }
        0x0600 => { // lock linear region
            r.cpu.set_cf(false);
        }
        _ => {
            static mut N: u32 = 0;
            unsafe { if N < 40 { let mut sp=SerialPort::com1(); let _=writeln!(sp, "[LE] INT 31h AX={:04X} no implementado", ax); N+=1; } }
            r.cpu.set_cf(false);
        }
    }
}

fn handle_int2f(r: &mut CpuRunner) {
    let ax = (r.cpu.eax & 0xFFFF) as u16;
    if ax == 0x1687 { // DPMI host presence
        r.cpu.eax = 0x0000; // DPMI available
        r.cpu.ebx = 0x0001; // 32-bit
        r.cpu.ecx = 0x0400; // CPU 486
        r.cpu.edx = 0x005A; // DPMI version 0.90
        r.cpu.esi = 0;
        r.cpu.es.sel = 0;
        r.cpu.edi = 0;
        let mut sp=SerialPort::com1(); let _=writeln!(sp, "[LE] INT 2Fh AX=1687h DPMI host reportado");
        return;
    }
    // default: pass
}

fn read_asciiz(mem: &[u8], addr: u32) -> String {
    let mut s = String::new();
    for i in 0..260u32 {
        let b = mem.get((addr.wrapping_add(i)) as usize).copied().unwrap_or(0);
        if b == 0 { break; }
        s.push(b as char);
    }
    s
}
