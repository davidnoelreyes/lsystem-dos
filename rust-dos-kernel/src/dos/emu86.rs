//! Emulador 8086 minimo (Hito 4, base). Ejecuta .COM en un espacio de 64 KiB.
//! Subconjunto suficiente para programas simples (INT 21h/20h, MOV, JMP, CALL,
//! PUSH/POP, operaciones basicas). No es un emulador completo de PC.

use super::regs::Regs;
use super::int21;
use crate::arch::serial::SerialPort;
use core::fmt::Write;

const MEM_SIZE: usize = 1024 * 1024; // 1 MiB espacio DOS

#[inline] fn a_i8(ax:u16)->i8 { ax as u8 as i8 }

pub struct Cpu8086 {
    pub ax: u16,
    pub bx: u16,
    pub cx: u16,
    pub dx: u16,
    pub si: u16,
    pub di: u16,
    pub bp: u16,
    pub sp: u16,
    pub ip: u16,
    pub cs: u16,
    pub ds: u16,
    pub es: u16,
    pub ss: u16,
    pub flags: u16, // bit0 CF, bit6 ZF, bit7 SF
    pub halted: bool,
    pub fault: bool,
    addr_cache: Option<(u8,u16,u16)>,
    rep_next: Option<u8>,
    seg_ov: Option<u16>,
    fpu: [f64; 8],
    fpu_top: usize,
    fpu_status: u16,
}

impl Cpu8086 {
    pub fn new() -> Self {
        Self {
            ax: 0, bx: 0, cx: 0, dx: 0, si: 0, di: 0, bp: 0, sp: 0xFFFE,
            ip: 0x100, cs: 0, ds: 0, es: 0, ss: 0, flags: 0x0002, halted: false, fault: false, addr_cache: None, rep_next: None, seg_ov: None, fpu: [0.0; 8], fpu_top: 0, fpu_status: 0,
        }
    }

    fn mem(&self, mem: &[u8; MEM_SIZE], seg: u16, off: u16) -> u8 {
        let addr = ((seg as usize) << 4).wrapping_add(off as usize) & 0xFFFFF;
        mem[addr]
    }
    fn mem16(&self, mem: &[u8; MEM_SIZE], seg: u16, off: u16) -> u16 {
        let lo = self.mem(mem, seg, off) as u16;
        let hi = self.mem(mem, seg, off.wrapping_add(1)) as u16;
        lo | (hi << 8)
    }
    fn set_mem(&self, mem: &mut [u8; MEM_SIZE], seg: u16, off: u16, v: u8) {
        let addr = ((seg as usize) << 4).wrapping_add(off as usize) & 0xFFFFF;
        mem[addr] = v;
    }
    fn set_mem16(&self, mem: &mut [u8; MEM_SIZE], seg: u16, off: u16, v: u16) {
        self.set_mem(mem, seg, off, v as u8);
        self.set_mem(mem, seg, off.wrapping_add(1), (v >> 8) as u8);
    }
    fn push(&mut self, mem: &mut [u8; MEM_SIZE], v: u16) {
        self.sp = self.sp.wrapping_sub(2);
        self.set_mem16(mem, self.ss, self.sp, v);
    }
    fn pop(&mut self, mem: &[u8; MEM_SIZE]) -> u16 {
        let v = self.mem16(mem, self.ss, self.sp);
        self.sp = self.sp.wrapping_add(2);
        v
    }
    fn fetch8(&mut self, mem: &[u8; MEM_SIZE]) -> u8 {
        let v = self.mem(mem, self.cs, self.ip);
        self.ip = self.ip.wrapping_add(1);
        v
    }
    fn fetch16(&mut self, mem: &[u8; MEM_SIZE]) -> u16 {
        let lo = self.fetch8(mem) as u16;
        let hi = self.fetch8(mem) as u16;
        lo | (hi << 8)
    }

    fn set_zs8(&mut self, v: u8) { self.flags &= !(0x0040 | 0x0080 | 0x0004); if v == 0 { self.flags |= 0x0040; } if v & 0x80 != 0 { self.flags |= 0x0080; } if (v.count_ones() & 1) == 0 { self.flags |= 0x0004; } }
    fn set_zs16(&mut self, v: u16) { self.flags &= !(0x0040 | 0x0080 | 0x0004); if v == 0 { self.flags |= 0x0040; } if v & 0x8000 != 0 { self.flags |= 0x0080; } if ((v as u8).count_ones() & 1) == 0 { self.flags |= 0x0004; } }
    /// EXEC (INT 21h AH=4Bh AL=0) para programas .COM hijos (anidado).
    fn exec_child(&mut self, mem:&mut [u8; MEM_SIZE], name_seg:u16, name_off:u16, pb_seg:u16, pb_off:u16) {
        static mut CHILD_IMG: [u8; 64*1024] = [0; 64*1024];
        static mut DEPTH: usize = 0;
        let depth = unsafe { DEPTH };
        if depth >= 2 { self.ax = 0x0008; self.flags |= 1; return; } // sin memoria
        // nombre del programa
        let nb = (((name_seg as usize) << 4) + name_off as usize) & 0xFFFFF;
        let mut name = [0u8; 64];
        let mut n = 0usize;
        loop { let b = mem[(nb + n) & 0xFFFFF]; if b == 0 || n >= 63 { break; } name[n] = b; n += 1; }
        if n == 0 { self.ax = 0x0002; self.flags |= 1; return; }
        // cola de comando del bloque de parametros
        let pb = (((pb_seg as usize) << 4) + pb_off as usize) & 0xFFFFF;
        let tail_off = u16::from_le_bytes([mem[pb + 2], mem[(pb + 3) & 0xFFFFF]]);
        let tail_seg = u16::from_le_bytes([mem[(pb + 4) & 0xFFFFF], mem[(pb + 5) & 0xFFFFF]]);
        // cargar imagen
        let img = unsafe { &mut *core::ptr::addr_of_mut!(CHILD_IMG) };
        let len = match crate::dos::int21::read_file_cwd(&name[..n], img) { Ok(l) if l > 0 => l, _ => { self.ax = 0x0002; self.flags |= 1; return; } };
        let seg: u16 = 0x8000 + (depth as u16) * 0x1000;
        if len >= 2 && matches!(u16::from_le_bytes([img[0], img[1]]), 0x5A4D | 0x4D5A) {
            // EXE hijo: cargar en seg+0x10 (PSP en seg) sin tocar la memoria del padre
            if len > 0xF000 { self.ax = 0x0008; self.flags |= 1; return; }
            let mut child = match prepare_exe_at(&img[..len], seg.wrapping_add(0x10), false) { Some(c) => c, None => { self.ax = 0x000B; self.flags |= 1; return; } };
            // cola de comando en el PSP del hijo
            let base = (seg as usize) << 4;
            if tail_seg != 0 || tail_off != 0 {
                let tb = (((tail_seg as usize) << 4) + tail_off as usize) & 0xFFFFF;
                let tl = mem[tb] as usize;
                mem[base + 0x80] = tl as u8;
                for i in 0..tl { mem[base + 0x81 + i] = mem[(tb + 1 + i) & 0xFFFFF]; }
                mem[base + 0x81 + tl] = 0x0D;
            }
            unsafe { DEPTH += 1; }
            child.run(mem, 2_000_000);
            unsafe { DEPTH -= 1; }
            self.ax = 0;
            self.flags &= !1;
            return;
        }
        let base = (seg as usize) << 4;
        for i in 0..0x10000usize { mem[(base + i) & 0xFFFFF] = 0; }
        // PSP
        mem[base] = 0xCD; mem[base + 1] = 0x20;
        mem[base + 0x80] = 0; mem[base + 0x81] = 0x0D;
        if tail_seg != 0 || tail_off != 0 {
            let tb = (((tail_seg as usize) << 4) + tail_off as usize) & 0xFFFFF;
            let tl = mem[tb] as usize;
            mem[base + 0x80] = tl as u8;
            for i in 0..tl { mem[base + 0x81 + i] = mem[(tb + 1 + i) & 0xFFFFF]; }
            mem[base + 0x81 + tl] = 0x0D;
        }
        mem[base + 0x0A] = 0; mem[base + 0x0B] = 0;
        mem[base + 0x0C] = seg as u8; mem[base + 0x0D] = (seg >> 8) as u8;
        // imagen .COM en seg:0x100
        let cl = core::cmp::min(len, 0xFF00);
        mem[base + 0x100..base + 0x100 + cl].copy_from_slice(&img[..cl]);
        let mut child = Cpu8086::new();
        child.cs = seg; child.ds = seg; child.es = seg; child.ss = seg; child.sp = 0xFFFE; child.ip = 0x100;
        unsafe { DEPTH += 1; }
        child.run(mem, 2_000_000);
        unsafe { DEPTH -= 1; }
        self.ax = 0;
        self.flags &= !1;
    }
    fn fpu_st(&self, i: usize) -> f64 { self.fpu[(self.fpu_top + i) & 7] }
    fn fpu_set(&mut self, i: usize, v: f64) { self.fpu[(self.fpu_top + i) & 7] = v; }
    fn fpu_push(&mut self, v: f64) {
        self.fpu_top = (self.fpu_top.wrapping_sub(1)) & 7;
        self.fpu[self.fpu_top] = v;
    }
    fn fpu_pop(&mut self) { self.fpu_top = (self.fpu_top + 1) & 7; }
    fn fpu_cmp(&mut self, v: f64) {
        let a = self.fpu_st(0);
        self.fpu_status &= !0x4500;
        if a > v { } else if a < v { self.fpu_status |= 0x0100; } else { self.fpu_status |= 0x4000; }
    }
    fn fpu_mem(&mut self, mem:&[u8; MEM_SIZE], addr: usize, n: usize) -> u64 {
        let mut v=0u64;
        for k in 0..n { v |= (mem[(addr+k)&0xFFFFF] as u64) << (8*k); }
        v
    }
    fn fpu_store(&mut self, mem:&mut [u8; MEM_SIZE], addr: usize, n: usize, v: u64) {
        for k in 0..n { mem[(addr+k)&0xFFFFF] = (v >> (8*k)) as u8; }
    }
    fn exec_fpu(&mut self, mem:&mut [u8; MEM_SIZE], op: u8) {
        let modrm = self.fetch8(mem);
        let m = (modrm >> 6) & 3;
        let reg = ((modrm >> 3) & 7) as usize;
        let rm = (modrm & 7) as usize;
        let addr = if m != 3 { let (seg, off) = self.rm_addr(mem, modrm); (((seg as usize) << 4) + off as usize) & 0xFFFFF } else { 0 };
        let f32v = |c: &Self| f32::from_le_bytes([mem[addr], mem[addr+1], mem[addr+2], mem[addr+3]]) as f64;
        let f64v = |c: &Self| f64::from_le_bytes([mem[addr], mem[addr+1], mem[addr+2], mem[addr+3], mem[addr+4], mem[addr+5], mem[addr+6], mem[addr+7]]);
        let _ = &f32v; let _ = &f64v;
        match op {
            0xD8 => {
                if m != 3 {
                    let v = f32v(self);
                    match reg { 0=>{let a=self.fpu_st(0); self.fpu_set(0,a+v);} 1=>{let a=self.fpu_st(0); self.fpu_set(0,a*v);}
                        2=>self.fpu_cmp(v), 3=>{self.fpu_cmp(v); self.fpu_pop();}
                        4=>{let a=self.fpu_st(0); self.fpu_set(0,a-v);} 5=>{let a=self.fpu_st(0); self.fpu_set(0,v-a);}
                        6=>{let a=self.fpu_st(0); self.fpu_set(0, if v!=0.0 {a/v} else {a});} 7=>{let a=self.fpu_st(0); self.fpu_set(0, if a!=0.0 {v/a} else {v});} _=>{} }
                } else {
                    match reg {
                        0=>{let v=self.fpu_st(rm); let a=self.fpu_st(0); self.fpu_set(0,a+v);}
                        1=>{let v=self.fpu_st(rm); let a=self.fpu_st(0); self.fpu_set(0,a*v);}
                        2=>{let v=self.fpu_st(rm); self.fpu_cmp(v);}
                        3=>{let v=self.fpu_st(rm); self.fpu_cmp(v); self.fpu_pop();}
                        4=>{let v=self.fpu_st(rm); let a=self.fpu_st(0); self.fpu_set(0,a-v);}
                        5=>{let v=self.fpu_st(rm); let a=self.fpu_st(0); self.fpu_set(0,v-a);}
                        6=>{let v=self.fpu_st(rm); let a=self.fpu_st(0); self.fpu_set(0, if v!=0.0 {a/v} else {a});}
                        7=>{let v=self.fpu_st(rm); let a=self.fpu_st(0); self.fpu_set(0, if a!=0.0 {v/a} else {v});}
                        _=>{}
                    }
                }
            }
            0xD9 => {
                if m != 3 {
                    match reg {
                        0=>{let v=f32v(self); self.fpu_push(v);}                      // FLD m32
                        2=>{let v=self.fpu_st(0); self.fpu_store(mem, addr, 4, (v as f32).to_bits() as u64);} // FST m32
                        3=>{let v=self.fpu_st(0); self.fpu_store(mem, addr, 4, (v as f32).to_bits() as u64); self.fpu_pop();} // FSTP m32
                        7=>{self.fpu_store(mem, addr, 2, 0x037F);}                    // FNSTCW
                        _=>{}
                    }
                } else {
                    match modrm {
                        0xC0..=0xC7 => { let v=self.fpu_st(rm); self.fpu_push(v); }   // FLD ST(i)
                        0xC8..=0xCF => { let a=self.fpu_st(0); let b=self.fpu_st(rm); self.fpu_set(0,b); self.fpu_set(rm,a); } // FXCH
                        0xE0 => { let a=self.fpu_st(0); self.fpu_set(0,-a); }          // FCHS
                        0xE1 => { let a=self.fpu_st(0); self.fpu_set(0, a.abs()); }    // FABS
                        0xE8 => self.fpu_push(1.0),                                    // FLD1
                        0xEE => self.fpu_push(0.0),                                    // FLDZ
                        _=>{}
                    }
                }
            }
            0xDA => {
                if m != 3 {
                    let v = self.fpu_mem(mem, addr, 4) as u32 as i32 as f64;
                    match reg { 0=>{let a=self.fpu_st(0); self.fpu_set(0,a+v);} 1=>{let a=self.fpu_st(0); self.fpu_set(0,a*v);}
                        2=>self.fpu_cmp(v), 3=>{self.fpu_cmp(v); self.fpu_pop();}
                        4=>{let a=self.fpu_st(0); self.fpu_set(0,a-v);} 5=>{let a=self.fpu_st(0); self.fpu_set(0,v-a);}
                        6=>{let a=self.fpu_st(0); self.fpu_set(0, if v!=0.0 {a/v} else {a});} 7=>{let a=self.fpu_st(0); self.fpu_set(0, if a!=0.0 {v/a} else {v});} _=>{} }
                } else if modrm == 0xE9 { // FUCOMPP
                    self.fpu_pop(); self.fpu_pop();
                }
            }
            0xDB => {
                if m != 3 {
                    match reg {
                        0=>{let v=self.fpu_mem(mem, addr, 4) as u32 as i32 as f64; self.fpu_push(v);} // FILD m32
                        2=>{let v=self.fpu_st(0) as i32 as u32; self.fpu_store(mem, addr, 4, v as u64);} // FIST m32
                        3=>{let v=self.fpu_st(0) as i32 as u32; self.fpu_store(mem, addr, 4, v as u64); self.fpu_pop();} // FISTP
                        _=>{}
                    }
                } else if modrm == 0xE3 { // FNINIT
                    self.fpu = [0.0; 8]; self.fpu_top = 0; self.fpu_status = 0;
                }
            }
            0xDC => {
                if m != 3 {
                    let v = f64v(self);
                    match reg { 0=>{let a=self.fpu_st(0); self.fpu_set(0,a+v);} 1=>{let a=self.fpu_st(0); self.fpu_set(0,a*v);}
                        4=>{let a=self.fpu_st(0); self.fpu_set(0,a-v);} 5=>{let a=self.fpu_st(0); self.fpu_set(0,v-a);}
                        6=>{let a=self.fpu_st(0); self.fpu_set(0, if v!=0.0 {a/v} else {a});} 7=>{let a=self.fpu_st(0); self.fpu_set(0, if a!=0.0 {v/a} else {v});} _=>{} }
                } else {
                    match reg {
                        0=>{let v=self.fpu_st(0); let a=self.fpu_st(rm); self.fpu_set(rm,a+v);}
                        1=>{let v=self.fpu_st(0); let a=self.fpu_st(rm); self.fpu_set(rm,a*v);}
                        4=>{let v=self.fpu_st(0); let a=self.fpu_st(rm); self.fpu_set(rm,a-v);}
                        5=>{let v=self.fpu_st(0); let a=self.fpu_st(rm); self.fpu_set(rm,v-a);}
                        6=>{let v=self.fpu_st(0); let a=self.fpu_st(rm); self.fpu_set(rm, if v!=0.0 {a/v} else {a});}
                        7=>{let v=self.fpu_st(0); let a=self.fpu_st(rm); self.fpu_set(rm, if a!=0.0 {v/a} else {v});}
                        _=>{}
                    }
                }
            }
            0xDD => {
                if m != 3 {
                    match reg {
                        0=>{let v=f64v(self); self.fpu_push(v);} // FLD m64
                        2=>{let v=self.fpu_st(0); self.fpu_store(mem, addr, 8, v.to_bits());} // FST m64
                        3=>{let v=self.fpu_st(0); self.fpu_store(mem, addr, 8, v.to_bits()); self.fpu_pop();} // FSTP m64
                        7=>{let st=self.fpu_status | (self.fpu_top as u16) << 11; self.fpu_store(mem, addr, 2, st as u64);} // FNSTSW
                        _=>{}
                    }
                } else if reg == 3 { // FSTP ST(i)
                    let v = self.fpu_st(0); self.fpu_set(rm, v); self.fpu_pop();
                }
            }
            0xDE => {
                if m != 3 {
                    let v = self.fpu_mem(mem, addr, 2) as i16 as f64;
                    match reg { 0=>{let a=self.fpu_st(0); self.fpu_set(0,a+v);} 1=>{let a=self.fpu_st(0); self.fpu_set(0,a*v);}
                        2=>self.fpu_cmp(v), 3=>{self.fpu_cmp(v); self.fpu_pop();}
                        4=>{let a=self.fpu_st(0); self.fpu_set(0,a-v);} 5=>{let a=self.fpu_st(0); self.fpu_set(0,v-a);}
                        6=>{let a=self.fpu_st(0); self.fpu_set(0, if v!=0.0 {a/v} else {a});} 7=>{let a=self.fpu_st(0); self.fpu_set(0, if a!=0.0 {v/a} else {v});} _=>{} }
                } else if modrm == 0xD9 { // FCOMPP
                    let v = self.fpu_st(1); self.fpu_cmp(v); self.fpu_pop(); self.fpu_pop();
                }
            }
            0xDF => {
                if m != 3 {
                    match reg {
                        0=>{let v=self.fpu_mem(mem, addr, 2) as i16 as f64; self.fpu_push(v);} // FILD m16
                        2=>{let v=self.fpu_st(0) as i16 as u16; self.fpu_store(mem, addr, 2, v as u64);} // FIST m16
                        3=>{let v=self.fpu_st(0) as i16 as u16; self.fpu_store(mem, addr, 2, v as u64); self.fpu_pop();} // FISTP m16
                        5=>{let v=self.fpu_mem(mem, addr, 8) as i64 as f64; self.fpu_push(v);} // FILD m64
                        7=>{let v=self.fpu_st(0) as i64 as u64; self.fpu_store(mem, addr, 8, v); self.fpu_pop();} // FISTP m64
                        _=>{}
                    }
                } else if modrm == 0xE0 { // FNSTSW AX
                    self.ax = self.fpu_status | ((self.fpu_top as u16) << 11);
                }
            }
            _ => {}
        }
    }
    fn shift8(&mut self, mem:&mut [u8; MEM_SIZE], modrm:u8, op2:u8, cnt:u8) {
        if cnt == 0 { return; }
        let mut v = self.rm8_get(mem, modrm);
        let mut cf = (self.flags & 1) != 0;
        let c = if op2 >= 4 { cnt.min(8) } else { cnt % 8 };
        for _ in 0..c {
            match op2 {
                0 => { let b = v >> 7; v = (v << 1) | b; cf = b != 0; }        // ROL
                1 => { let b = v & 1; v = (v >> 1) | (b << 7); cf = b != 0; }  // ROR
                2 => { let b = v >> 7; v = (v << 1) | cf as u8; cf = b != 0; } // RCL
                3 => { let b = v & 1; v = (v >> 1) | ((cf as u8) << 7); cf = b != 0; } // RCR
                4 | 6 => { cf = (v >> 7) != 0; v <<= 1; }                      // SHL/SAL
                5 => { cf = (v & 1) != 0; v >>= 1; }                           // SHR
                7 => { cf = (v & 1) != 0; v = ((v as i8) >> 1) as u8; }        // SAR
                _ => {}
            }
        }
        self.rm8_set(mem, modrm, v);
        self.set_zs8(v);
        if op2 != 6 { self.flags = (self.flags & !1) | cf as u16; }
    }
    fn shift16(&mut self, mem:&mut [u8; MEM_SIZE], modrm:u8, op2:u8, cnt:u8) {
        if cnt == 0 { return; }
        let mut v = self.rm16_get(mem, modrm);
        let mut cf = (self.flags & 1) != 0;
        let c = if op2 >= 4 { cnt.min(16) } else { cnt % 16 };
        for _ in 0..c {
            match op2 {
                0 => { let b = v >> 15; v = (v << 1) | b; cf = b != 0; }
                1 => { let b = v & 1; v = (v >> 1) | (b << 15); cf = b != 0; }
                2 => { let b = v >> 15; v = (v << 1) | cf as u16; cf = b != 0; }
                3 => { let b = v & 1; v = (v >> 1) | ((cf as u16) << 15); cf = b != 0; }
                4 | 6 => { cf = (v >> 15) != 0; v <<= 1; }
                5 => { cf = (v & 1) != 0; v >>= 1; }
                7 => { cf = (v & 1) != 0; v = ((v as i16) >> 1) as u16; }
                _ => {}
            }
        }
        self.rm16_set(mem, modrm, v);
        self.set_zs16(v);
        if op2 != 6 { self.flags = (self.flags & !1) | cf as u16; }
    }
    fn set_of(&mut self, on: bool) { self.flags = (self.flags & !0x0800) | if on { 0x0800 } else { 0 }; }
    fn set_addf8(&mut self, a: u8, b: u8, r: u8, cin: u8) { self.set_of((!(a ^ b) & (a ^ r) & 0x80) != 0); self.flags = (self.flags & !1) | if (a as u16)+(b as u16)+(cin as u16) > 0xFF {1} else {0}; }
    fn set_addf16(&mut self, a: u16, b: u16, r: u16, cin: u16) { self.set_of((!(a ^ b) & (a ^ r) & 0x8000) != 0); self.flags = (self.flags & !1) | if (a as u32)+(b as u32)+(cin as u32) > 0xFFFF {1} else {0}; }
    fn set_subf8(&mut self, a: u8, b: u8, r: u8, cin: u8) { self.set_of(((a ^ b) & (a ^ r) & 0x80) != 0); self.flags = (self.flags & !1) | if (a as u16) < (b as u16)+(cin as u16) {1} else {0}; }
    fn set_subf16(&mut self, a: u16, b: u16, r: u16, cin: u16) { self.set_of(((a ^ b) & (a ^ r) & 0x8000) != 0); self.flags = (self.flags & !1) | if (a as u32) < (b as u32)+(cin as u32) {1} else {0}; }
    fn zf(&self) -> bool { self.flags & 0x0040 != 0 }
    fn cf(&self) -> bool { self.flags & 0x0001 != 0 }
    fn sf(&self) -> bool { self.flags & 0x0080 != 0 }

    fn get_reg8(&self, r: u8) -> u8 {
        match r { 0=> (self.ax & 0xFF) as u8, 1=> (self.cx & 0xFF) as u8, 2=> (self.dx & 0xFF) as u8, 3=> (self.bx & 0xFF) as u8,
            4=> (self.ax>>8) as u8, 5=> (self.cx>>8) as u8, 6=> (self.dx>>8) as u8, 7=> (self.bx>>8) as u8, _=>0 }
    }
    fn set_reg8(&mut self, r: u8, v: u8) {
        match r {
            0=> self.ax = (self.ax & 0xFF00) | v as u16,
            1=> self.cx = (self.cx & 0xFF00) | v as u16,
            2=> self.dx = (self.dx & 0xFF00) | v as u16,
            3=> self.bx = (self.bx & 0xFF00) | v as u16,
            4=> self.ax = (self.ax & 0x00FF) | ((v as u16)<<8),
            5=> self.cx = (self.cx & 0x00FF) | ((v as u16)<<8),
            6=> self.dx = (self.dx & 0x00FF) | ((v as u16)<<8),
            7=> self.bx = (self.bx & 0x00FF) | ((v as u16)<<8),
            _=>{}
        }
    }
    fn get_reg16(&self, r: u8) -> u16 {
        match r { 0=>self.ax,1=>self.cx,2=>self.dx,3=>self.bx,4=>self.sp,5=>self.bp,6=>self.si,7=>self.di,_=>0 }
    }
    fn set_reg16(&mut self, r: u8, v: u16) {
        match r { 0=>self.ax=v,1=>self.cx=v,2=>self.dx=v,3=>self.bx=v,4=>self.sp=v,5=>self.bp=v,6=>self.si=v,7=>self.di=v,_=>{} }
    }
    fn get_sreg(&self, r: u8) -> u16 { match r { 0=>self.es,1=>self.cs,2=>self.ss,3=>self.ds,_=>0 } }
    fn set_sreg(&mut self, r: u8, v: u16) { match r { 0=>self.es=v,1=>self.cs=v,2=>self.ss=v,3=>self.ds=v,_=>{} } }

    fn rm_addr(&mut self, mem: &[u8; MEM_SIZE], modrm: u8) -> (u16,u16) {
        if let Some((cm, cs, co)) = self.addr_cache { if cm == modrm { return (cs, co); } }
        let m = (modrm >> 6) & 3;
        let rm = modrm & 7;
        if m == 3 { return (0, 0); }
        // segmento por defecto: SS para direccionamiento con BP, DS para el resto;
        // un override explicito (CS/DS/ES/SS) gana siempre.
        let mut seg = if rm == 2 || rm == 3 { self.ss } else { self.ds };
        let mut off: u16 = match rm {
            0 => self.bx.wrapping_add(self.si),
            1 => self.bx.wrapping_add(self.di),
            2 => self.bp.wrapping_add(self.si),
            3 => self.bp.wrapping_add(self.di),
            4 => self.si,
            5 => self.di,
            6 => { if m == 0 { self.fetch16(mem) } else { self.bp } }
            7 => self.bx,
            _ => 0,
        };
        if m == 1 { let d = self.fetch8(mem) as i8 as i16 as u16; off = off.wrapping_add(d); }
        else if m == 2 { let d = self.fetch16(mem); off = off.wrapping_add(d); }
        if let Some(s) = self.seg_ov { seg = s; }
        self.addr_cache = Some((modrm, seg, off));
        (seg, off)
    }
    fn rm8_get(&mut self, mem: &[u8; MEM_SIZE], modrm: u8) -> u8 {
        let m=(modrm>>6)&3; let rm=modrm&7;
        if m==3 { return self.get_reg8(rm); }
        let (seg,off)=self.rm_addr(mem, modrm);
        self.mem(mem,seg,off)
    }
    fn rm8_set(&mut self, mem: &mut [u8; MEM_SIZE], modrm: u8, v:u8) {
        let m=(modrm>>6)&3; let rm=modrm&7;
        if m==3 { self.set_reg8(rm,v); return; }
        let (seg,off)=self.rm_addr(mem, modrm);
        self.set_mem(mem,seg,off,v);
    }
    fn rm16_get(&mut self, mem: &[u8; MEM_SIZE], modrm: u8) -> u16 {
        let m=(modrm>>6)&3; let rm=modrm&7;
        if m==3 { return self.get_reg16(rm); }
        let (seg,off)=self.rm_addr(mem, modrm);
        self.mem16(mem,seg,off)
    }
    fn rm16_set(&mut self, mem: &mut [u8; MEM_SIZE], modrm: u8, v:u16) {
        let m=(modrm>>6)&3; let rm=modrm&7;
        if m==3 { self.set_reg16(rm,v); return; }
        let (seg,off)=self.rm_addr(mem, modrm);
        self.set_mem16(mem,seg,off,v);
    }

    fn do_int(&mut self, mem: &mut [u8; MEM_SIZE], num: u8) {
        unsafe {
            static mut TRAZA_ON: bool = false;
            static mut TRAZA_N: u32 = 0;
            if !TRAZA_ON && exetrace_on() { TRAZA_ON = true; }
            if TRAZA_ON && TRAZA_N < 400 && matches!(num, 0x10|0x13|0x20|0x21) {
                TRAZA_N += 1;
                let mut s = SerialPort::com1();
                let _ = writeln!(s, "[EXETR] INT {:02X} AX={:04X} BX={:04X} CX={:04X} DX={:04X} DS={:04X} ES={:04X} CS:IP={:04X}:{:04X}", num, self.ax, self.bx, self.cx, self.dx, self.ds, self.es, self.cs, self.ip);
            }
        }
        if num == 0x20 { crate::dos::int21::set_exit_code(0); self.halted = true; return; }
        // INTs no gestionadas nativamente: despachar por la tabla de vectores
        // (permite handlers enlazados por el programa, p.ej. INT 0 por div/cero).
        if !matches!(num, 0x10|0x13|0x16|0x20|0x21|0x60) {
            let vec = crate::dos::int21::vector_linear(num);
            if vec != 0 {
                self.push(mem, self.flags);
                self.push(mem, self.cs);
                self.push(mem, self.ip);
                self.cs = ((vec >> 4) & 0xFFFF) as u16;
                self.ip = (vec & 0xF) as u16;
                return;
            }
        }
        if num == 0x21 {
            let mut regs = Regs::zero();
            regs.rax = self.ax as u64;
            regs.rbx = self.bx as u64;
            regs.rcx = self.cx as u64;
            regs.rdx = self.dx as u64;
            regs.rsi = self.si as u64;
            regs.rdi = self.di as u64;
            // DS:DX -> puntero lineal al buffer dentro de la memoria emulada.
            // Usamos el flag FLAT_PTR via addr_to_far inverso: pasamos segmento plano 0 y dx como offset
            // pero la memoria emulada es un array propio. Para soportarlo, cuando DS==0 usamos
            // la direccion como offset en mem[].
            // Mapeo: si ds==0, base = &mem[0], puntero = dx.
            // Para simplificar: copiamos a una ventana temporal no es posible sin alloc.
            // En su lugar, inyectamos DS como base lineal del buffer emulado.
            let base = mem.as_ptr() as u64;
            let ds_base = base + ((self.ds as u64) << 4);
            regs.ds = 1u64<<63 | ds_base; // FLAT_PTR_FLAG
            regs.es = 1u64<<63 | (base + ((self.es as u64) << 4));
            // dx ya esta en rdx
            // Para AH=4Ch terminar
            let ah = (self.ax >> 8) as u8;
            if ah == 0x4C || ah == 0x00 { crate::dos::int21::set_exit_code(self.ax as u8); self.halted = true; return; }
            if ah == 0x4B && (self.ax & 0xFF) == 0 && session_active() {
                self.exec_child(mem, self.ds, self.dx, self.es, self.bx);
                return;
            }
            // AH=0Ah: entrada con buffer (max, len, chars, CR) desde la cola DOS
            if ah == 0x0A {
                let base = (((self.ds as usize) << 4) + self.dx as usize) & 0xFFFFF;
                let max = mem[base] as usize;
                let mut n = mem[base + 1] as usize;
                loop {
                    match pop_dos_key() {
                        Some(ch) => {
                            if ch == 13 {
                                mem[(base + 2 + n) & 0xFFFFF] = 13;
                                mem[(base + 1) & 0xFFFFF] = (n + 1) as u8;
                                teletype(mem, 13, 0x07); teletype(mem, 10, 0x07);
                                return;
                            }
                            if ch == 8 { if n > 0 { n -= 1; teletype(mem, 8, 0x07); } continue; }
                            if ch >= 32 && n + 1 < max {
                                mem[(base + 2 + n) & 0xFFFFF] = ch; n += 1; teletype(mem, ch, 0x07);
                            }
                        }
                        None => {
                            mem[(base + 1) & 0xFFFFF] = n as u8;
                            if session_active() { self.ip = self.ip.wrapping_sub(2); }
                            return;
                        }
                    }
                }
            }
            // AH=40h a stdout/stderr: escribir en la pantalla de texto
            if ah == 0x40 && (self.bx == 1 || self.bx == 2) {
                let base = (((self.ds as usize) << 4) + self.dx as usize) & 0xFFFFF;
                let cnt = self.cx as usize;
                for i in 0..cnt { let b = mem[(base + i) & 0xFFFFF]; teletype(mem, b, 0x07); }
                self.ax = cnt as u16;
                return;
            }
            // AH=3Fh del handle 0 (stdin): leer de la cola DOS
            if ah == 0x3F && self.bx == 0 {
                let base = (((self.ds as usize) << 4) + self.dx as usize) & 0xFFFFF;
                let cnt = self.cx as usize;
                let mut n = 0usize;
                while n < cnt {
                    match pop_dos_key() {
                        Some(ch) => { mem[(base + n) & 0xFFFFF] = ch; n += 1; if ch == 13 { break; } }
                        None => { if session_active() { self.ip = self.ip.wrapping_sub(2); } break; }
                    }
                }
                self.ax = n as u16;
                return;
            }
            if ah == 0x0B { // check input status
                self.ax = (self.ax & 0xFF00) | if peek_dos_key().is_some() { 0xFF } else { 0 };
                return;
            }
            if matches!(ah, 0x01 | 0x07 | 0x08) || (ah == 0x06 && (self.dx as u8) == 0xFF) {
                // entrada de consola desde la cola de teclado DOS
                match pop_dos_key() {
                    Some(ch) => { self.ax = (self.ax & 0xFF00) | ch as u16; }
                    None => {
                        self.ax &= 0xFF00;
                        // bloqueo real (solo AH=01/07/08): reintentar INT 21h
                        if session_active() && ah != 0x06 { self.ip = self.ip.wrapping_sub(2); }
                    }
                }
                return;
            }
            if session_active() {
                if ah == 0x02 { teletype(mem, self.dx as u8, 0x07); }
                else if ah == 0x09 {
                    let base = (((self.ds as usize) << 4) + self.dx as usize) & 0xFFFFF;
                    let mut a = base;
                    while a - base < 4096 {
                        let b = mem[a & 0xFFFFF];
                        if b == b'$' { break; }
                        teletype(mem, b, 0x07);
                        a += 1;
                    }
                }
            }
            let ds0 = regs.ds; let es0 = regs.es;
            int21::dispatch(&mut regs);
            // devolver al programa los cambios de segmento que haga DOS
            // (32h/35h/52h/5Dh...), solo si son punteros reales, no FLAT del kernel
            if regs.ds != ds0 && (regs.ds & (1u64<<63)) == 0 { self.ds = regs.ds as u16; }
            if regs.es != es0 && (regs.es & (1u64<<63)) == 0 { self.es = regs.es as u16; }
            if ah == 0x4A && !regs.carry() {
                // PSP:02h = nuevo tope tras resize (ES + BX)
                let top = self.es.wrapping_add(self.bx);
                let psp = ((self.es as usize) << 4) & 0xFFFFF;
                mem[psp + 0x02] = top as u8; mem[psp + 0x03] = (top >> 8) as u8;
            }
            if ah == 0x25 && !regs.carry() {
                // espejo de AH=25h en la IVT de la memoria emulada
                let v = (self.ax & 0xFF) as usize * 4;
                mem[v] = self.dx as u8; mem[v+1] = (self.dx >> 8) as u8;
                mem[v+2] = self.ds as u8; mem[v+3] = (self.ds >> 8) as u8;
            }
            self.ax = regs.ax();
            self.bx = regs.bx();
            self.cx = regs.cx();
            self.dx = regs.dx();
            if regs.carry() { self.flags |= 1; } else { self.flags &= !1; }
            return;
        }
        // INT 10h (video BIOS) - stubs mínimos
        if num == 0x10 {
            let ah = (self.ax >> 8) as u8;
            match ah {
                0x00 => { // set video mode (texto 80x25): limpia pantalla
                    unsafe { TEXT_ROW=0; TEXT_COL=0; }
                    for r in 0..25 { for c in 0..80 { let o=0xB8000+(r*80+c)*2; mem[o]=b' '; mem[o+1]=0x07; } }
                }
                0x02 => { unsafe { TEXT_ROW=(self.dx>>8) as usize %25; TEXT_COL=(self.dx&0xFF) as usize %80; } }
                0x03 => { unsafe { self.dx=((TEXT_ROW as u16)<<8)|(TEXT_COL as u16); } self.cx = 0x0607; }
                0x05 => {} // select page
                0x06 | 0x07 => { let rows=self.ax as usize & 0xFF; let attr=((self.bx>>8) as u8) & 0x7F; text_scroll(mem, rows, attr); }
                0x08 => { unsafe { self.ax = 0x0720 | (mem[0xB8000 + (TEXT_ROW*80+TEXT_COL)*2] as u16); } }
                0x09 => { // escribir caracter+atributo en el cursor
                    let ch=self.ax as u8; let attr=self.bx as u8; let cnt=core::cmp::min(self.cx, 80u16) as usize;
                    for _ in 0..cnt {
                        unsafe {
                            let off=0xB8000 + (TEXT_ROW*80+TEXT_COL)*2;
                            mem[off]=ch; mem[off+1]=attr;
                            TEXT_COL+=1; if TEXT_COL>=80 { TEXT_COL=0; TEXT_ROW+=1; if TEXT_ROW>=25 { text_scroll(mem,1,0x07); TEXT_ROW=24; } }
                        }
                    }
                }
                0x0A => { // escribir caracter (mantiene atributo)
                    let ch=self.ax as u8; let cnt=core::cmp::min(self.cx, 80u16) as usize;
                    for _ in 0..cnt {
                        unsafe {
                            let off=0xB8000 + (TEXT_ROW*80+TEXT_COL)*2;
                            mem[off]=ch;
                            TEXT_COL+=1; if TEXT_COL>=80 { TEXT_COL=0; TEXT_ROW+=1; if TEXT_ROW>=25 { text_scroll(mem,1,0x07); TEXT_ROW=24; } }
                        }
                    }
                }
                0x0E => { teletype(mem, self.ax as u8, ((self.bx as u8) & 0x0F) | 0x07); }
                0x0F => { self.ax = 0x5003; self.bx = 0; } // get video mode
                0x13 => { // write string (BIOS extension)
                    let cnt=core::cmp::min(self.cx as usize, 4096);
                    let attr=self.bx as u8;
                    let mut base=(((self.es as usize) << 4) + self.bp as usize) & 0xFFFFF;
                    let al=self.ax as u8;
                    for _ in 0..cnt {
                        let ch=mem[base]; base+=1;
                        if al & 2 != 0 { let a=mem[base]; base+=1; teletype(mem, ch, a); }
                        else { teletype(mem, ch, if al & 1 != 0 { attr } else { 0x07 }); }
                    }
                    unsafe { TEXT_ROW=(self.dx>>8) as usize %25; TEXT_COL=(self.dx&0xFF) as usize %80; }
                }
                0x1A => { self.ax = 0x1A1A; self.bx = 0x0008; self.cx = 0x0000; }
                _ => {}
            }
            return;
        }
        // INT 15h (servicios varios del BIOS)
        if num == 0x15 {
            let ah = (self.ax >> 8) as u8;
            match ah {
                0x86 => { // esperar CX:DX microsegundos (limitado a 1s)
                    let us = ((self.cx as u32) << 16) | self.dx as u32;
                    let ticks = core::cmp::min(us / 10000, 100);
                    let t0 = crate::arch::pit::ticks() as u32;
                    while (crate::arch::pit::ticks() as u32).wrapping_sub(t0) < ticks.max(1) { core::hint::spin_loop(); }
                    self.flags &= !1;
                }
                0x88 => { self.ax &= 0xFF00; self.flags &= !1; } // memoria extendida: 0 KB
                0x24 => { self.ax = (self.ax & 0xFF00) | 0; self.flags &= !1; } // A20
                0xC0 => { self.flags |= 1; } // sin configuracion de sistema
                _ => { self.flags |= 1; }
            }
            return;
        }
        // INT 17h (impresora): todo OK, sin hardware
        if num == 0x17 {
            self.ax = (self.ax & 0xFF00) | 0x90;
            self.flags &= !1;
            return;
        }
        // INT 1Ah (reloj del sistema)
        if num == 0x1A {
            let ah = (self.ax >> 8) as u8;
            match ah {
                0x00 => {
                    let t = crate::arch::pit::ticks() as u32;
                    self.cx = (t >> 16) as u16;
                    self.dx = (t & 0xFFFF) as u16;
                    self.ax &= 0xFF00; // AL=0: no paso de medianoche
                }
                0x01 => {} // fijar ticks: ignorado
                0x02 => {
                    let r = crate::drivers::rtc::read();
                    self.cx = ((r.hour as u16) << 8) | r.minute as u16;
                    self.dx = (r.second as u16) << 8;
                }
                0x04 => {
                    let r = crate::drivers::rtc::read();
                    self.cx = ((((r.year % 100) / 10) as u16) << 12) | (((r.year % 10) as u16) << 8)
                           | ((((r.month / 10) as u16) << 4) | (r.month % 10) as u16);
                    self.dx = ((((r.day / 10) as u16) << 12) | (((r.day % 10) as u16) << 8));
                }
                _ => {}
            }
            return;
        }
        // INT 25h/26h (lectura/escritura absoluta de disco)
        if num == 0x25 || num == 0x26 {
            let drive = self.ax as u8; // AL
            let count = self.cx as u32;
            let start = self.dx as u32;
            let buf = (((self.ds as usize) << 4) + self.bx as usize) & 0xFFFFF;
            let mut err: u16 = 0;
            if !(drive == 2 || drive == 3 || drive >= 0x80) { err = 0x0001; }
            if err == 0 {
                for i in 0..count {
                    let mut sb = [0u8; 512];
                    if num == 0x25 {
                        if crate::dos::int21::read_disk_raw(start as u64 + i as u64, &mut sb).is_err() { err = 0x0200; break; }
                        for k in 0..512 { mem[(buf + (i as usize) * 512 + k) & 0xFFFFF] = sb[k]; }
                    } else {
                        for k in 0..512 { sb[k] = mem[(buf + (i as usize) * 512 + k) & 0xFFFFF]; }
                        if crate::dos::int21::write_disk_raw(start as u64 + i as u64, &sb).is_err() { err = 0x0200; break; }
                    }
                }
            }
            if err != 0 { self.flags |= 1; self.ax = err; } else { self.flags &= !1; self.ax = 0; }
            // convencion DOS real: los flags quedan en la pila del llamante
            self.push(mem, self.flags);
            return;
        }
        // INT 13h (disk BIOS) sobre el disco ATA montado
        if num == 0x13 {
            let ah = (self.ax >> 8) as u8;
            let dl = self.dx as u8;
            let mut status = 0u8;
            if dl < 0x80 {
                status = 0x01; // sin disquete emulado
            } else {
                match ah {
                    0x00 => {} // reset
                    0x08 => { // parametros de unidad
                        let total = unsafe { crate::dos::int21::disk_total_sectors() };
                        let spt = 63u32;
                        let heads = 16u32;
                        let cyls = (total / (spt * heads)).max(1);
                        let c = cyls - 1;
                        self.cx = (((c & 0xFF) as u16) << 8) | ((((c >> 8) & 0x03) as u16) << 6) | ((spt as u16) & 0x3F);
                        self.dx = (((heads - 1) as u16) << 8) | 0x01;
                    }
                    0x41 => { // extensions present
                        if self.bx == 0x55AA {
                            self.bx = 0xAA55;
                            self.ax = (self.ax & 0x00FF) | 0x3000; // EDD 3.0
                            self.cx = (self.cx & 0xFF00) | 0x0001; // fixed disk access
                            self.flags &= !1;
                        } else { status = 0x01; }
                    }
                    0x42 | 0x43 => { // extended read/write (DAP en DS:SI)
                        let dap = (((self.ds as usize) << 4) + self.si as usize) & 0xFFFFF;
                        let count = u16::from_le_bytes([mem[dap + 2], mem[(dap + 3) & 0xFFFFF]]) as u32;
                        let off = u16::from_le_bytes([mem[(dap + 4) & 0xFFFFF], mem[(dap + 5) & 0xFFFFF]]);
                        let seg = u16::from_le_bytes([mem[(dap + 6) & 0xFFFFF], mem[(dap + 7) & 0xFFFFF]]);
                        let lba = u64::from_le_bytes([mem[(dap + 8) & 0xFFFFF], mem[(dap + 9) & 0xFFFFF], mem[(dap + 10) & 0xFFFFF], mem[(dap + 11) & 0xFFFFF], mem[(dap + 12) & 0xFFFFF], mem[(dap + 13) & 0xFFFFF], mem[(dap + 14) & 0xFFFFF], mem[(dap + 15) & 0xFFFFF]]);
                        let buf_addr = (((seg as usize) << 4) + off as usize) & 0xFFFFF;
                        for i in 0..count {
                            if ah == 0x42 {
                                let mut sb = [0u8; 512];
                                if crate::dos::int21::read_disk_raw(lba + i as u64, &mut sb).is_err() { status = 0x04; break; }
                                for k in 0..512 { mem[(buf_addr + (i as usize) * 512 + k) & 0xFFFFF] = sb[k]; }
                            } else {
                                let mut sb = [0u8; 512];
                                for k in 0..512 { sb[k] = mem[(buf_addr + (i as usize) * 512 + k) & 0xFFFFF]; }
                                if crate::dos::int21::write_disk_raw(lba + i as u64, &sb).is_err() { status = 0x0A; break; }
                            }
                        }
                    }
                    0x48 => { // enhanced drive parameters
                        let buf = (((self.ds as usize) << 4) + self.si as usize) & 0xFFFFF;
                        let total = unsafe { crate::dos::int21::disk_total_sectors() } as u32;
                        let cyls = (total / (63 * 16)).max(1);
                        let w = |mem: &mut [u8; MEM_SIZE], a: usize, v: u16| { mem[a] = v as u8; mem[(a + 1) & 0xFFFFF] = (v >> 8) as u8; };
                        w(mem, buf, 26);
                        w(mem, (buf + 2) & 0xFFFFF, 0x0002); // geometria valida
                        w(mem, (buf + 4) & 0xFFFFF, cyls as u16);
                        w(mem, (buf + 6) & 0xFFFFF, 16);
                        w(mem, (buf + 8) & 0xFFFFF, 63);
                    }
                    0x02 | 0x03 => { // leer / escribir sectores
                        let count = (self.ax & 0xFF) as u32;
                        let cyl = (((self.cx & 0xC0) as u32) >> 6) | (((self.cx >> 8) as u32) << 2);
                        let sec = (self.cx & 0x3F) as u32;
                        let head = ((self.dx >> 8) & 0xFF) as u32;
                        let lba = (cyl * 16 + head) * 63 + sec.saturating_sub(1);
                        let buf_addr = (((self.es as usize) << 4) + self.bx as usize) & 0xFFFFF;
                        for i in 0..count {
                            if ah == 0x02 {
                                let mut sb = [0u8; 512];
                                if crate::dos::int21::read_disk_raw(lba as u64 + i as u64, &mut sb).is_err() { status = 0x04; break; }
                                for k in 0..512 { mem[(buf_addr + (i as usize) * 512 + k) & 0xFFFFF] = sb[k]; }
                            } else {
                                let mut sb = [0u8; 512];
                                for k in 0..512 { sb[k] = mem[(buf_addr + (i as usize) * 512 + k) & 0xFFFFF]; }
                                if crate::dos::int21::write_disk_raw(lba as u64 + i as u64, &sb).is_err() { status = 0x0A; break; }
                            }
                        }
                    }
                    _ => status = 0x01,
                }
            }
            self.ax = (self.ax & 0x00FF) | ((status as u16) << 8);
            if status != 0 { self.flags |= 1; } else { self.flags &= !1; }
            return;
        }
        // INT 33h (mouse DOS) sobre el raton PS/2 real
        if num == 0x33 {
            let ax = self.ax;
            match ax {
                0x0000 => { self.ax = 0xFFFF; self.bx = 2; } // reset: raton presente, 2 botones
                0x0003 => { // get position + buttons
                    let ms = crate::drivers::ps2::mouse_state();
                    self.cx = ms.x as u16; self.dx = ms.y as u16; self.bx = ms.buttons as u16;
                }
                0x0004 => { // set position
                    let ms = crate::drivers::ps2::mouse_state();
                    let dx = self.cx as i32 - ms.x; // CX = x
                    let dy = self.dx as i32 - ms.y; // DX = y
                    crate::drivers::ps2::inject_mouse(dx, dy, ms.buttons);
                }
                0x0005 | 0x0006 => { // button press/release info
                    let ms = crate::drivers::ps2::mouse_state();
                    self.bx = ms.buttons as u16; self.ax = if ms.buttons != 0 { 1 } else { 0 };
                }
                0x0007 | 0x0008 => {} // min/max: ignorado
                0x000B => { // read motion counters (usamos posicion actual)
                    let ms = crate::drivers::ps2::mouse_state();
                    self.cx = ms.x as u16; self.dx = ms.y as u16;
                }
                _ => {}
            }
            return;
        }
        // INT 2Fh (multiplexor DOS)
        if num == 0x2F {
            match self.ax {
                0x1600 => { self.ax = 0x1600; } // Windows no presente (AL=0)
                0x1680 => { self.ax = 0x1680; } // liberar timeslice: hecho (AL=0)
                0x1687 => { self.ax = 0x1687; } // sin host DPMI en modo real (AL=0)
                0x4300 => { self.ax = 0x4300; } // sin XMS (AL=0)
                _ => {}
            }
            return;
        }
        // INT 16h (keyboard BIOS)
        if num == 0x16 {
            let ah = (self.ax >> 8) as u8;
            match ah {
                0x00 | 0x10 => {
                    match pop_dos_key() {
                        Some(ch) => self.ax = ((scan_of(ch) as u16) << 8) | ch as u16,
                        None => {
                            self.ax = 0;
                            // bloqueo real: reintentar el INT 16h (CD 16) mientras no haya tecla
                            if session_active() { self.ip = self.ip.wrapping_sub(2); }
                        }
                    }
                }
                0x01 | 0x11 => {
                    match peek_dos_key() {
                        Some(ch) => { self.ax = ((scan_of(ch) as u16) << 8) | ch as u16; self.flags &= !0x40; }
                        None => { self.flags |= 0x40; }
                    }
                }
                0x02 => { self.ax = (self.ax & 0x00FF) | ((self.flags & 0xFF) << 8); }
                _ => {}
            }
            return;
        }
        // INT 15h (servicios sistema) - stubs
        if num == 0x15 {
            let ah = (self.ax >> 8) as u8;
            match ah {
                0x88 => { self.ax = 0; self.flags &= !1; } // extended memory size
                0xC0 => { self.flags |= 1; } // no config table
                _ => { self.flags |= 1; }
            }
            return;
        }
        // INT 1Ah (timer/RTC)
        if num == 0x1A {
            let ah = (self.ax >> 8) as u8;
            match ah {
                0x00 => { self.cx = 0; self.dx = 0; }
                0x02 => { self.cx = 0x1234; self.dx = 0x5600; self.flags &= !1; }
                0x04 => { self.cx = 0x2026; self.dx = 0x1217; self.flags &= !1; }
                _ => { self.flags &= !1; }
            }
            return;
        }
        // INT 2Fh (multiplex) - XMS / DPMI detection
        if num == 0x2F {
            if self.ax == 0x4300 { self.ax = 0x0080; return; } // XMS instalado
            if self.ax == 0x4310 { self.es = 0; self.bx = 0; return; } // entry stub (no usable real)
            if self.ax == 0x1687 {
                // DPMI host presente (fase base): reportar versión/entry stub
                let (ax,bx,cx,dx) = crate::dpmi_host::int2f_1687();
                self.ax = ax; self.bx = bx; self.cx = cx; self.dx = dx; self.si = 0; self.es = 0; self.di = 0;
                return;
            }
            if self.ax == 0x1686 { self.ax = 0; return; } // no mode switch
            if (self.ax >> 8) == 0x16 { self.ax = 0; return; }
            self.ax = 0;
            return;
        }
        // INT 67h (EMS/VCPI)
        if num == 0x67 {
            let mut r = crate::vcpi::VcpiRegs { ax:self.ax,bx:self.bx,cx:self.cx,dx:self.dx,si:self.si,di:self.di,es:self.es };
            let _ = crate::vcpi::handle_int67(&mut r);
            self.ax=r.ax; self.bx=r.bx; self.cx=r.cx; self.dx=r.dx; self.si=r.si; self.di=r.di; self.es=r.es;
            return;
        }
        // INT 31h (DPMI) - fase 3: delega en dpmi_host (base real, sin PM completo)
        if num == 0x31 {
            let ax = self.ax;
            // 0300h Simulate Real Mode Interrupt (DPMI). Usa estructura DPMI_REGS en ES:DI (emulada).
            if ax == 0x0300 {
                let int_no = self.bx as u8; // BL
                let di = self.di as usize;
                let es = self.es as usize;
                let base = ((es << 4) + di) & 0xFFFFF;
                let rd16 = |m:&[u8;MEM_SIZE], off:usize| -> u16 {
                    let a=(base+off)&0xFFFFF; u16::from_le_bytes([m[a], m[(a+1)&0xFFFFF]])
                };
                let rd32 = |m:&[u8;MEM_SIZE], off:usize| -> u32 {
                    let a=(base+off)&0xFFFFF; u32::from_le_bytes([m[a], m[(a+1)&0xFFFFF], m[(a+2)&0xFFFFF], m[(a+3)&0xFFFFF]])
                };
                let wr16 = |m:&mut [u8;MEM_SIZE], off:usize, v:u16| {
                    let a=(base+off)&0xFFFFF; let b=v.to_le_bytes(); m[a]=b[0]; m[(a+1)&0xFFFFF]=b[1];
                };
                let wr32 = |m:&mut [u8;MEM_SIZE], off:usize, v:u32| {
                    let a=(base+off)&0xFFFFF; let b=v.to_le_bytes(); m[a]=b[0]; m[(a+1)&0xFFFFF]=b[1]; m[(a+2)&0xFFFFF]=b[2]; m[(a+3)&0xFFFFF]=b[3];
                };
                // cargar registros desde struct (DPMI_REGS: DI,SI,BP,res,BX,DX,CX,AX,flags,ES,DS,FS,GS,IP,CS,SP,SS)
                let old_ax=self.ax; let old_bx=self.bx; let old_cx=self.cx; let old_dx=self.dx; let old_si=self.si; let old_di=self.di; let old_bp=self.bp; let old_ds=self.ds; let old_es=self.es;
                self.di = rd16(mem,0x00); self.si = rd16(mem,0x04); self.bp = rd16(mem,0x08);
                self.bx = rd16(mem,0x10); self.dx = rd16(mem,0x14); self.cx = rd16(mem,0x18); self.ax = rd16(mem,0x1C);
                let rflags = rd16(mem,0x20); self.ds = rd16(mem,0x22); self.es = rd16(mem,0x24);
                // ejecutar int
                self.flags = (self.flags & 0xFF00) | (rflags & 0x00FF);
                self.do_int(mem, int_no);
                // escribir de vuelta
                wr16(mem,0x00,self.di); wr16(mem,0x04,self.si); wr16(mem,0x08,self.bp);
                wr16(mem,0x10,self.bx); wr16(mem,0x14,self.dx); wr16(mem,0x18,self.cx); wr16(mem,0x1C,self.ax);
                wr16(mem,0x20,(self.flags & 0x00FF) | (rflags & 0xFF00)); wr16(mem,0x22,self.ds); wr16(mem,0x24,self.es);
                // restaurar regs del llamador DPMI (excepto carry)
                self.ax=old_ax; self.bx=old_bx; self.cx=old_cx; self.dx=old_dx; self.si=old_si; self.di=old_di; self.bp=old_bp; self.ds=old_ds; self.es=old_es;
                self.flags &= !1;
                let mut s=SerialPort::com1(); let _=writeln!(s, "[emu86] INT 31h/0300 sim INT {:02X} (DPMI_REGS)", int_no);
                return;
            }
            // 0500h: get free memory information (ES:DI buffer)
            if ax == 0x0500 {
                let base = ((self.es as usize) << 4).wrapping_add(self.di as usize) & 0xFFFFF;
                let wr32m = |m:&mut [u8;MEM_SIZE], off:usize, v:u32| { let a=(base+off)&0xFFFFF; let b=v.to_le_bytes(); m[a]=b[0]; m[(a+1)&0xFFFFF]=b[1]; m[(a+2)&0xFFFFF]=b[2]; m[(a+3)&0xFFFFF]=b[3]; };
                // estructura DPMI FreeMemInfo (48 bytes)
                for i in 0..48 { let a=(base+i)&0xFFFFF; mem[a]=0; }
                wr32m(mem, 0x00, 0x00FF0000); // largest available free block
                wr32m(mem, 0x04, 0x00FF0000); // max unlocked page alloc
                wr32m(mem, 0x08, 0x0000FFFF); // max locked page alloc
                wr32m(mem, 0x0C, 0x00010000); // linear addr space size pages
                wr32m(mem, 0x10, 0x0000FF00); // unlocked pages
                wr32m(mem, 0x14, 0x00000100); // free physical pages
                wr32m(mem, 0x18, 0x00010000); // total physical pages
                wr32m(mem, 0x1C, 0x00010000); // free linear addr space pages
                wr32m(mem, 0x20, 0x00001000); // swap/file partition pages
                self.flags &= !1;
                return;
            }
            let (rax,rbx,rcx,rdx,carry) = crate::dpmi_host::int31_dispatch(self.ax, self.bx, self.cx, self.dx);
            self.ax=rax; self.bx=rbx; self.cx=rcx; self.dx=rdx;
            if carry { self.flags |= 1; } else { self.flags &= !1; }
            let mut s=SerialPort::com1(); let _=writeln!(s, "[emu86] INT 31h DPMI AX={:04X} carry={}", ax, carry as u8);
            return;
        }
        // INT 33h (mouse) - stub
        if num == 0x33 {
            let ax = self.ax;
            match ax {
                0x0000 => { self.ax = 0; self.bx = 0; } // no mouse
                0x0003 => { self.bx = 0; self.cx = 0; self.dx = 0; }
                _ => { self.ax = 0; }
            }
            return;
        }
        // INT 60h (Packet Driver)
        if num == 0x60 {
            let ah = (self.ax >> 8) as u8;
            if ah == 0x02 { // access_type: register receiver ES:DI
                let (ax, _dx, carry) = crate::net::pktdrv::handle_int60(ah, self.bx);
                unsafe {
                    for r in crate::net::pktdrv::RECEIVERS.iter_mut() {
                        if r.active && r.handle == ax { r.es = self.es; r.di = self.di; r.typ = self.dx; break; }
                    }
                }
                self.ax = ax; self.dx = 0; if carry { self.flags |= 1; } else { self.flags &= !1; }
                return;
            }
            if ah == 0x04 { // send_pkt
                let len = self.cx as usize;
                let base = ((self.ds as usize) << 4).wrapping_add(self.si as usize) & 0xFFFFF;
                let mut frame=[0u8;1600];
                let n = core::cmp::min(len, frame.len());
                for i in 0..n { frame[i] = mem[(base+i)&0xFFFFF]; }
                let ok = unsafe { crate::net::pktdrv::send_frame_direct(&frame[..n]).is_ok() };
                self.ax = 0; if !ok { self.flags |= 1; } else { self.flags &= !1; }
                return;
            }
            if ah == 0x06 { // get_address
                unsafe {
                    let base = ((self.es as usize) << 4).wrapping_add(self.di as usize) & 0xFFFFF;
                    let mac = crate::net::pktdrv::PKT.mac;
                    for i in 0..6 { mem[(base+i)&0xFFFFF]=mac[i]; }
                    self.cx = 6;
                }
                self.ax = 0; self.flags &= !1;
                return;
            }
            let (ax, dx, carry) = crate::net::pktdrv::handle_int60(ah, self.bx);
            self.ax = ax; self.dx = dx;
            if carry { self.flags |= 1; } else { self.flags &= !1; }
            return;
        }
        // INT no soportado: trazar algunos
        static mut INT_N: u32 = 0;
        unsafe { if INT_N < 40 { let mut s=SerialPort::com1(); let _=writeln!(s, "[emu86] INT {:02X} AX={:04X} BX={:04X} CX={:04X} DX={:04X}", num, self.ax, self.bx, self.cx, self.dx); INT_N+=1; } }
    }

    pub fn run(&mut self, mem: &mut [u8; MEM_SIZE], max_steps: usize) {
        let mut steps = 0usize;
        while !self.halted && steps < max_steps {
            steps += 1;
            let mut seg_override: Option<u16> = None;
            self.addr_cache = None;
            if self.cs != 0 && exetrace_on() {
                unsafe {
                    let r = &mut RING[RING_N & 511];
                    r[0]=self.cs; r[1]=self.ip; r[2]=self.ax; r[3]=self.bx; r[4]=self.cx; r[5]=self.dx;
                    r[6]=self.si; r[7]=self.di; r[8]=self.bp; r[9]=self.sp; r[10]=self.ds; r[11]=self.es; r[12]=self.ss;
                    FLAGS_LOG[RING_N & 511] = self.flags;
                    RING_N += 1;
                }
            }
            let mut op = self.fetch8(mem);
            let mut rep: Option<u8> = self.rep_next.take();
            // Prefixos de segmento / REP
            loop {
                match op {
                    0x26 => { seg_override = Some(self.es); op = self.fetch8(mem); continue; }
                    0x2E => { seg_override = Some(self.cs); op = self.fetch8(mem); continue; }
                    0x36 => { seg_override = Some(self.ss); op = self.fetch8(mem); continue; }
                    0x3E => { seg_override = Some(self.ds); op = self.fetch8(mem); continue; }
                    0xF2 | 0xF3 => { rep = Some(op); op = self.fetch8(mem); continue; }
                    _ => break,
                }
            }
            let op = if op == 0x82 { 0x80 } else { op }; // 0x82 = alias de 0x80
            // REP con CX=0 no ejecuta la operacion de cadena
            if rep.is_some() && self.cx == 0 && matches!(op, 0xA4|0xA5|0xA6|0xA7|0xAA|0xAB|0xAC|0xAD|0xAE|0xAF) { continue; }
            let op_ip = self.ip.wrapping_sub(1);
            self.seg_ov = seg_override;
            match op {
                0x90 => {} // NOP
                0x91..=0x97 => { let r=op-0x90; let tmp=self.ax; self.ax=self.get_reg16(r); self.set_reg16(r,tmp); } // XCHG AX,r16
                0xB0..=0xB7 => { let r=op-0xB0; let v=self.fetch8(mem); self.set_reg8(r,v); } // MOV r8,imm8
                0xB8..=0xBF => { let r=op-0xB8; let v=self.fetch16(mem); self.set_reg16(r,v); } // MOV r16,imm16
                0xCD => { let n=self.fetch8(mem); self.do_int(mem,n); }
                0xC3 => { self.ip = self.pop(mem); } // RET
                0xC6 => { let modrm=self.fetch8(mem); if ((modrm>>3)&7)==0 { let _=self.rm8_get(mem, modrm); /* eval addr */ let imm=self.fetch8(mem); self.rm8_set(mem,modrm,imm);} else { self.halted=true; } }
                0xC7 => { let modrm=self.fetch8(mem); if ((modrm>>3)&7)==0 { let _=self.rm16_get(mem,modrm); let imm=self.fetch16(mem); self.rm16_set(mem,modrm,imm);} else { self.halted=true; } }
                0x88 => { let modrm=self.fetch8(mem); let reg=(modrm>>3)&7; let v=self.get_reg8(reg); self.rm8_set(mem,modrm,v); }
                0x89 => { let modrm=self.fetch8(mem); let reg=(modrm>>3)&7; let v=self.get_reg16(reg); self.rm16_set(mem,modrm,v); }
                0x8A => { let modrm=self.fetch8(mem); let reg=(modrm>>3)&7; let v=self.rm8_get(mem,modrm); self.set_reg8(reg,v); }
                0x8B => { let modrm=self.fetch8(mem); let reg=(modrm>>3)&7; let v=self.rm16_get(mem,modrm); self.set_reg16(reg,v); }
                0x8E => { let modrm=self.fetch8(mem); let sreg=(modrm>>3)&3; let v=self.rm16_get(mem,modrm); self.set_sreg(sreg,v); }
                0x8C => { let modrm=self.fetch8(mem); let sreg=(modrm>>3)&3; let v=self.get_sreg(sreg); self.rm16_set(mem,modrm,v); }
                0xE8 => { let rel=self.fetch16(mem) as i16; self.push(mem, self.ip); self.ip = self.ip.wrapping_add(rel as u16); } // CALL rel16
                0xE9 => { let rel=self.fetch16(mem) as i16; self.ip = self.ip.wrapping_add(rel as u16); } // JMP rel16
                0xEB => { let rel=self.fetch8(mem) as i8; self.ip = self.ip.wrapping_add(rel as u16); } // JMP rel8
                0x74 => { let rel=self.fetch8(mem) as i8; if self.zf() { self.ip=self.ip.wrapping_add(rel as u16);} } // JE
                0x75 => { let rel=self.fetch8(mem) as i8; if !self.zf() { self.ip=self.ip.wrapping_add(rel as u16);} } // JNE
                0x72 => { let rel=self.fetch8(mem) as i8; if self.cf() { self.ip=self.ip.wrapping_add(rel as u16);} } // JB
                0x73 => { let rel=self.fetch8(mem) as i8; if !self.cf() { self.ip=self.ip.wrapping_add(rel as u16);} } // JAE
                0x70 => { let rel=self.fetch8(mem) as i8; /* JO */ if self.flags&0x0800!=0 { self.ip=self.ip.wrapping_add(rel as u16);} }
                0x71 => { let rel=self.fetch8(mem) as i8; /* JNO */ if self.flags&0x0800==0 { self.ip=self.ip.wrapping_add(rel as u16);} }
                0x76 => { let rel=self.fetch8(mem) as i8; /* JBE */ if self.cf()||self.zf() { self.ip=self.ip.wrapping_add(rel as u16);} }
                0x77 => { let rel=self.fetch8(mem) as i8; /* JA */ if !self.cf()&&!self.zf() { self.ip=self.ip.wrapping_add(rel as u16);} }
                0x78 => { let rel=self.fetch8(mem) as i8; /* JS */ if self.sf() { self.ip=self.ip.wrapping_add(rel as u16);} }
                0x79 => { let rel=self.fetch8(mem) as i8; /* JNS */ if !self.sf() { self.ip=self.ip.wrapping_add(rel as u16);} }
                0x7C => { let rel=self.fetch8(mem) as i8; /* JL */ let of=self.flags&0x0800!=0; let sf=self.sf(); if sf!=of { self.ip=self.ip.wrapping_add(rel as u16);} }
                0x7D => { let rel=self.fetch8(mem) as i8; /* JGE */ let of=self.flags&0x0800!=0; let sf=self.sf(); if sf==of { self.ip=self.ip.wrapping_add(rel as u16);} }
                0x7E => { let rel=self.fetch8(mem) as i8; /* JLE */ let of=self.flags&0x0800!=0; let sf=self.sf(); if self.zf()||sf!=of { self.ip=self.ip.wrapping_add(rel as u16);} }
                0x7F => { let rel=self.fetch8(mem) as i8; /* JG */ let of=self.flags&0x0800!=0; let sf=self.sf(); if !self.zf()&&sf==of { self.ip=self.ip.wrapping_add(rel as u16);} }
                0xE2 => { let rel=self.fetch8(mem) as i8; self.cx=self.cx.wrapping_sub(1); if self.cx!=0 { self.ip=self.ip.wrapping_add(rel as u16);} } // LOOP
                0xE3 => { let rel=self.fetch8(mem) as i8; if self.cx==0 { self.ip=self.ip.wrapping_add(rel as u16);} } // JCXZ
                0xC2 => { let imm=self.fetch16(mem); self.ip=self.pop(mem); self.sp=self.sp.wrapping_add(imm); } // RET imm16
                0x06 => { self.push(mem, self.es); } // PUSH ES
                0x07 => { self.es = self.pop(mem); } // POP ES
                0x0E => { self.push(mem, self.cs); } // PUSH CS
                0x16 => { self.push(mem, self.ss); } // PUSH SS
                0x17 => { self.ss = self.pop(mem); } // POP SS
                0x1E => { self.push(mem, self.ds); } // PUSH DS
                0x1F => { self.ds = self.pop(mem); } // POP DS
                0x50..=0x57 => { let r=op-0x50; let v=self.get_reg16(r); self.push(mem, v); } // PUSH r16
                0x58..=0x5F => { let r=op-0x58; let v=self.pop(mem); self.set_reg16(r,v); } // POP r16
                0x9C => { self.push(mem, self.flags); } // PUSHF
                0x9D => { self.flags = self.pop(mem); } // POPF
                0xF8 => { self.flags &= !1; } // CLC
                0xF9 => { self.flags |= 1; } // STC
                0xFC => { self.flags &= !0x0400; } // CLD
                0xFD => { self.flags |= 0x0400; } // STD
                0xFA => { /* CLI ignore */ }
                0xFB => { /* STI ignore */ }
                0xAA => { // STOSB
                    let addr = ((self.es as usize) << 4) + self.di as usize;
                    if addr < mem.len() { mem[addr] = self.ax as u8; }
                    if self.flags & 0x0400 == 0 { self.di=self.di.wrapping_add(1); } else { self.di=self.di.wrapping_sub(1); }
                }
                0xAB => { // STOSW
                    let addr = ((self.es as usize) << 4) + self.di as usize;
                    if addr+1 < mem.len() { let v=self.ax; mem[addr]=v as u8; mem[addr+1]=(v>>8) as u8; }
                    if self.flags & 0x0400 == 0 { self.di=self.di.wrapping_add(2); } else { self.di=self.di.wrapping_sub(2); }
                }
                0xAC => { // LODSB
                    let seg = seg_override.unwrap_or(self.ds);
                    let addr = ((seg as usize) << 4) + self.si as usize;
                    let v = if addr < mem.len() { mem[addr] } else { 0 };
                    self.ax = (self.ax & 0xFF00) | v as u16;
                    if self.flags & 0x0400 == 0 { self.si=self.si.wrapping_add(1); } else { self.si=self.si.wrapping_sub(1); }
                }
                0xA4 => { // MOVSB
                    let src = ((self.ds as usize) << 4) + self.si as usize;
                    let dst = ((self.es as usize) << 4) + self.di as usize;
                    let v = if src < mem.len() { mem[src] } else { 0 };
                    if dst < mem.len() { mem[dst]=v; }
                    let step = if self.flags & 0x0400 == 0 { 1u16 } else { (-1i16) as u16 };
                    self.si=self.si.wrapping_add(step); self.di=self.di.wrapping_add(step);
                }
                0xA5 => { // MOVSW
                    let src = ((self.ds as usize) << 4) + self.si as usize;
                    let dst = ((self.es as usize) << 4) + self.di as usize;
                    let lo = if src < mem.len() { mem[src] } else { 0 };
                    let hi = if src+1 < mem.len() { mem[src+1] } else { 0 };
                    if dst < mem.len() { mem[dst]=lo; }
                    if dst+1 < mem.len() { mem[dst+1]=hi; }
                    let step = if self.flags & 0x0400 == 0 { 2u16 } else { (-2i16) as u16 };
                    self.si=self.si.wrapping_add(step); self.di=self.di.wrapping_add(step);
                }
                0xC9 => { self.sp=self.bp; self.bp=self.pop(mem); } // LEAVE
                0xC8 => { let imm16=self.fetch16(mem); let imm8=self.fetch8(mem); self.push(mem,self.bp); let frame=self.sp; self.bp=frame; self.sp=self.sp.wrapping_sub(imm16); let _=imm8; } // ENTER (simplified)
                0x3C => { let imm=self.fetch8(mem); let a=self.ax as u8; let r=a.wrapping_sub(imm); self.set_zs8(r); self.set_subf8(a,imm,r,0); }
                0x3D => { let imm=self.fetch16(mem); let a=self.ax; let r=a.wrapping_sub(imm); self.set_zs16(r); self.set_subf16(a,imm,r,0); }
                0x80 => { let modrm=self.fetch8(mem); let reg=(modrm>>3)&7; let a=self.rm8_get(mem,modrm); let imm=self.fetch8(mem);
                    match reg {
                        0=>{let v=a.wrapping_add(imm); self.rm8_set(mem,modrm,v); self.set_zs8(v); self.set_addf8(a,imm,v,0);}, 2=>{let c=(self.flags&1) as u8; let v=a.wrapping_add(imm).wrapping_add(c); self.rm8_set(mem,modrm,v); self.set_zs8(v); self.set_addf8(a,imm,v,c);}, 3=>{let c=(self.flags&1) as u8; let v=a.wrapping_sub(imm).wrapping_sub(c); self.rm8_set(mem,modrm,v); self.set_zs8(v); self.set_subf8(a,imm,v,c);},
                        1=>{let v=a|imm; self.rm8_set(mem,modrm,v); self.set_zs8(v);},
                        4=>{let v=a&imm; self.rm8_set(mem,modrm,v); self.set_zs8(v);},
                        5=>{let v=a.wrapping_sub(imm); self.rm8_set(mem,modrm,v); self.set_zs8(v); self.set_subf8(a,imm,v,0);},
                        6=>{let v=a^imm; self.rm8_set(mem,modrm,v); self.set_zs8(v);},
                        7=>{let v=a.wrapping_sub(imm); self.set_zs8(v); self.set_subf8(a,imm,v,0);},
                        _=>{}
                    } }
                0x81 => { let modrm=self.fetch8(mem); let reg=(modrm>>3)&7; let a=self.rm16_get(mem,modrm); let imm=self.fetch16(mem);
                    match reg {
                        0=>{let v=a.wrapping_add(imm); self.rm16_set(mem,modrm,v); self.set_zs16(v); self.set_addf16(a,imm,v,0);}, 2=>{let c=self.flags&1; let v=a.wrapping_add(imm).wrapping_add(c); self.rm16_set(mem,modrm,v); self.set_zs16(v); self.set_addf16(a,imm,v,c);}, 3=>{let c=self.flags&1; let v=a.wrapping_sub(imm).wrapping_sub(c); self.rm16_set(mem,modrm,v); self.set_zs16(v); self.set_subf16(a,imm,v,c);},
                        1=>{let v=a|imm; self.rm16_set(mem,modrm,v); self.set_zs16(v);},
                        4=>{let v=a&imm; self.rm16_set(mem,modrm,v); self.set_zs16(v);},
                        5=>{let v=a.wrapping_sub(imm); self.rm16_set(mem,modrm,v); self.set_zs16(v); self.flags=(self.flags&!1)|if a<imm{1}else{0};},
                        6=>{let v=a^imm; self.rm16_set(mem,modrm,v); self.set_zs16(v);},
                        7=>{let v=a.wrapping_sub(imm); self.set_zs16(v); self.flags=(self.flags&!1)|if a<imm{1}else{0};},
                        _=>{}
                    } }
                0x83 => { let modrm=self.fetch8(mem); let reg=(modrm>>3)&7; let a=self.rm16_get(mem,modrm); let imm=self.fetch8(mem) as i8 as i16 as u16;
                    match reg {
                        0=>{let v=a.wrapping_add(imm); self.rm16_set(mem,modrm,v); self.set_zs16(v);},
                        1=>{let v=a|imm; self.rm16_set(mem,modrm,v); self.set_zs16(v);},
                        4=>{let v=a&imm; self.rm16_set(mem,modrm,v); self.set_zs16(v);},
                        5=>{let v=a.wrapping_sub(imm); self.rm16_set(mem,modrm,v); self.set_zs16(v); self.flags=(self.flags&!1)|if a<imm{1}else{0};},
                        6=>{let v=a^imm; self.rm16_set(mem,modrm,v); self.set_zs16(v);},
                        7=>{let v=a.wrapping_sub(imm); self.set_zs16(v); self.flags=(self.flags&!1)|if a<imm{1}else{0};},
                        _=>{}
                    } }
                0x40..=0x47 => { let r=op-0x40; let a=self.get_reg16(r); let v=a.wrapping_add(1); self.set_reg16(r,v); self.set_zs16(v); self.set_of(a==0x7FFF); } // INC r16
                0x48..=0x4F => { let r=op-0x48; let a=self.get_reg16(r); let v=a.wrapping_sub(1); self.set_reg16(r,v); self.set_zs16(v); self.set_of(a==0x8000); } // DEC r16
                0x50..=0x57 => { let v=self.get_reg16(op-0x50); self.push(mem,v); } // PUSH r16
                0x58..=0x5F => { let v=self.pop(mem); self.set_reg16(op-0x58,v); } // POP r16
                0x1E => self.push(mem, self.ds),
                0x1F => { self.ds = self.pop(mem); }
                0x06 => self.push(mem, self.es),
                0x07 => { self.es = self.pop(mem); }
                0x0E => self.push(mem, self.cs),
                0xAA => { self.set_mem(mem, self.es, self.di, (self.ax & 0xFF) as u8); self.di = self.di.wrapping_add(1); } // STOSB
                0xAC => { let v=self.mem(mem, self.ds, self.si); self.ax=(self.ax&0xFF00)|v as u16; self.si=self.si.wrapping_add(1); } // LODSB
                0xF4 => { self.halted = true; } // HLT
                0xFA => {} // CLI (ignored)
                0xFB => {} // STI (ignored)
                0xFC => {} // CLD
                0xFD => {} // STD
                0xA0 => { let off=self.fetch16(mem); let v=self.mem(mem, self.ds, off); self.ax=(self.ax&0xFF00)|v as u16; }
                0xA1 => { let off=self.fetch16(mem); self.ax=self.mem16(mem, self.ds, off); }
                0xA2 => { let off=self.fetch16(mem); self.set_mem(mem,self.ds,off,(self.ax&0xFF) as u8); }
                0xA3 => { let off=self.fetch16(mem); self.set_mem16(mem,self.ds,off,self.ax); }
                0xA4 => { let v=self.mem(mem,self.ds,self.si); self.set_mem(mem,self.es,self.di,v); self.si=self.si.wrapping_add(1); self.di=self.di.wrapping_add(1); }
                0xA5 => { let v=self.mem16(mem,self.ds,self.si); self.set_mem16(mem,self.es,self.di,v); self.si=self.si.wrapping_add(2); self.di=self.di.wrapping_add(2); }
                0xA6 => { let a=self.mem(mem,self.ds,self.si); let b=self.mem(mem,self.es,self.di); let v=a.wrapping_sub(b); self.set_zs8(v); self.flags=(self.flags&!1)|if a<b{1}else{0}; self.si=self.si.wrapping_add(1); self.di=self.di.wrapping_add(1); }
                0xAE => { let a=(self.ax&0xFF) as u8; let b=self.mem(mem,self.es,self.di); let v=a.wrapping_sub(b); self.set_zs8(v); self.flags=(self.flags&!1)|if a<b{1}else{0}; self.di=self.di.wrapping_add(1); }
                0xAF => { let a=self.ax; let b=self.mem16(mem,self.es,self.di); let v=a.wrapping_sub(b); self.set_zs16(v); self.flags=(self.flags&!1)|if a<b{1}else{0}; self.di=self.di.wrapping_add(2); }
                0x32 => { let modrm=self.fetch8(mem); let reg=(modrm>>3)&7; let v=self.rm8_get(mem,modrm); let a=self.get_reg8(reg); let r=a^v; self.set_reg8(reg,r); self.set_zs8(r); }
                0x33 => { let modrm=self.fetch8(mem); let reg=(modrm>>3)&7; let v=self.rm16_get(mem,modrm); let a=self.get_reg16(reg); let r=a^v; self.set_reg16(reg,r); self.set_zs16(r); }
                0x30 => { let modrm=self.fetch8(mem); let reg=(modrm>>3)&7; let v=self.get_reg8(reg); let a=self.rm8_get(mem,modrm); let r=a^v; self.rm8_set(mem,modrm,r); self.set_zs8(r); }
                0x31 => { let modrm=self.fetch8(mem); let reg=(modrm>>3)&7; let v=self.get_reg16(reg); let a=self.rm16_get(mem,modrm); let r=a^v; self.rm16_set(mem,modrm,r); self.set_zs16(r); }
                0x02 => { let modrm=self.fetch8(mem); let reg=(modrm>>3)&7; let v=self.rm8_get(mem,modrm); let a=self.get_reg8(reg); let r=a.wrapping_add(v); self.set_reg8(reg,r); self.set_zs8(r); self.set_addf8(a,v,r,0); }
                0x03 => { let modrm=self.fetch8(mem); let reg=(modrm>>3)&7; let v=self.rm16_get(mem,modrm); let a=self.get_reg16(reg); let r=a.wrapping_add(v); self.set_reg16(reg,r); self.set_zs16(r); self.set_addf16(a,v,r,0); }
                0x00 => { let modrm=self.fetch8(mem); let reg=(modrm>>3)&7; let v=self.get_reg8(reg); let a=self.rm8_get(mem,modrm); let r=a.wrapping_add(v); self.rm8_set(mem,modrm,r); self.set_zs8(r); self.set_addf8(a,v,r,0); }
                0x01 => { let modrm=self.fetch8(mem); let reg=(modrm>>3)&7; let v=self.get_reg16(reg); let a=self.rm16_get(mem,modrm); let r=a.wrapping_add(v); self.rm16_set(mem,modrm,r); self.set_zs16(r); self.set_addf16(a,v,r,0); }
                0x2A => { let modrm=self.fetch8(mem); let reg=(modrm>>3)&7; let v=self.rm8_get(mem,modrm); let a=self.get_reg8(reg); let r=a.wrapping_sub(v); self.set_reg8(reg,r); self.set_zs8(r); self.set_subf8(a,v,r,0); }
                0x2B => { let modrm=self.fetch8(mem); let reg=(modrm>>3)&7; let v=self.rm16_get(mem,modrm); let a=self.get_reg16(reg); let r=a.wrapping_sub(v); self.set_reg16(reg,r); self.set_zs16(r); self.set_subf16(a,v,r,0); }
                0x28 => { let modrm=self.fetch8(mem); let reg=(modrm>>3)&7; let v=self.get_reg8(reg); let a=self.rm8_get(mem,modrm); let r=a.wrapping_sub(v); self.rm8_set(mem,modrm,r); self.set_zs8(r); self.set_subf8(a,v,r,0); }
                0x29 => { let modrm=self.fetch8(mem); let reg=(modrm>>3)&7; let v=self.get_reg16(reg); let a=self.rm16_get(mem,modrm); let r=a.wrapping_sub(v); self.rm16_set(mem,modrm,r); self.set_zs16(r); self.set_subf16(a,v,r,0); }
                0x38 => { let modrm=self.fetch8(mem); let reg=(modrm>>3)&7; let v=self.get_reg8(reg); let a=self.rm8_get(mem,modrm); let r=a.wrapping_sub(v); self.set_zs8(r); self.set_subf8(a,v,r,0); }
                0x39 => { let modrm=self.fetch8(mem); let reg=(modrm>>3)&7; let v=self.get_reg16(reg); let a=self.rm16_get(mem,modrm); let r=a.wrapping_sub(v); self.set_zs16(r); self.set_subf16(a,v,r,0); }
                0x3A => { let modrm=self.fetch8(mem); let reg=(modrm>>3)&7; let v=self.rm8_get(mem,modrm); let a=self.get_reg8(reg); let r=a.wrapping_sub(v); self.set_zs8(r); self.set_subf8(a,v,r,0); }
                0x3B => { let modrm=self.fetch8(mem); let reg=(modrm>>3)&7; let v=self.rm16_get(mem,modrm); let a=self.get_reg16(reg); let r=a.wrapping_sub(v); self.set_zs16(r); self.set_subf16(a,v,r,0); }
                0x20 => { let modrm=self.fetch8(mem); let reg=(modrm>>3)&7; let v=self.get_reg8(reg); let a=self.rm8_get(mem,modrm); let r=a&v; self.rm8_set(mem,modrm,r); self.set_zs8(r); }
                0x21 => { let modrm=self.fetch8(mem); let reg=(modrm>>3)&7; let v=self.get_reg16(reg); let a=self.rm16_get(mem,modrm); let r=a&v; self.rm16_set(mem,modrm,r); self.set_zs16(r); }
                0x22 => { let modrm=self.fetch8(mem); let reg=(modrm>>3)&7; let v=self.rm8_get(mem,modrm); let a=self.get_reg8(reg); let r=a&v; self.set_reg8(reg,r); self.set_zs8(r); }
                0x23 => { let modrm=self.fetch8(mem); let reg=(modrm>>3)&7; let v=self.rm16_get(mem,modrm); let a=self.get_reg16(reg); let r=a&v; self.set_reg16(reg,r); self.set_zs16(r); }
                0x08 => { let modrm=self.fetch8(mem); let reg=(modrm>>3)&7; let v=self.get_reg8(reg); let a=self.rm8_get(mem,modrm); let r=a|v; self.rm8_set(mem,modrm,r); self.set_zs8(r); }
                0x09 => { let modrm=self.fetch8(mem); let reg=(modrm>>3)&7; let v=self.get_reg16(reg); let a=self.rm16_get(mem,modrm); let r=a|v; self.rm16_set(mem,modrm,r); self.set_zs16(r); }
                0x0A => { let modrm=self.fetch8(mem); let reg=(modrm>>3)&7; let v=self.rm8_get(mem,modrm); let a=self.get_reg8(reg); let r=a|v; self.set_reg8(reg,r); self.set_zs8(r); }
                0x0B => { let modrm=self.fetch8(mem); let reg=(modrm>>3)&7; let v=self.rm16_get(mem,modrm); let a=self.get_reg16(reg); let r=a|v; self.set_reg16(reg,r); self.set_zs16(r); }
                0x84 => { let modrm=self.fetch8(mem); let reg=(modrm>>3)&7; let v=self.get_reg8(reg); let a=self.rm8_get(mem,modrm); let r=a&v; self.set_zs8(r); }
                0x85 => { let modrm=self.fetch8(mem); let reg=(modrm>>3)&7; let v=self.get_reg16(reg); let a=self.rm16_get(mem,modrm); let r=a&v; self.set_zs16(r); }
                0xA8 => { let imm=self.fetch8(mem); let r=(self.ax as u8)&imm; self.set_zs8(r); }
                0xA9 => { let imm=self.fetch16(mem); let r=self.ax&imm; self.set_zs16(r); }
                0x04 => { let imm=self.fetch8(mem); let a=self.ax as u8; let r=a.wrapping_add(imm); self.ax=(self.ax&0xFF00)|r as u16; self.set_zs8(r); self.set_addf8(a,imm,r,0); }
                0x05 => { let imm=self.fetch16(mem); let a=self.ax; let r=a.wrapping_add(imm); self.ax=r; self.set_zs16(r); self.set_addf16(a,imm,r,0); }
                0x2C => { let imm=self.fetch8(mem); let a=self.ax as u8; let r=a.wrapping_sub(imm); self.ax=(self.ax&0xFF00)|r as u16; self.set_zs8(r); self.set_subf8(a,imm,r,0); }
                0x2D => { let imm=self.fetch16(mem); let a=self.ax; let r=a.wrapping_sub(imm); self.ax=r; self.set_zs16(r); self.set_subf16(a,imm,r,0); }
                0x24 => { let imm=self.fetch8(mem); let r=(self.ax as u8)&imm; self.ax=(self.ax&0xFF00)|r as u16; self.set_zs8(r); }
                0x25 => { let imm=self.fetch16(mem); let r=self.ax&imm; self.ax=r; self.set_zs16(r); }
                0x0C => { let imm=self.fetch8(mem); let r=(self.ax as u8)|imm; self.ax=(self.ax&0xFF00)|r as u16; self.set_zs8(r); }
                0x0D => { let imm=self.fetch16(mem); let r=self.ax|imm; self.ax=r; self.set_zs16(r); }
                0x34 => { let imm=self.fetch8(mem); let r=(self.ax as u8)^imm; self.ax=(self.ax&0xFF00)|r as u16; self.set_zs8(r); }
                0x35 => { let imm=self.fetch16(mem); let r=self.ax^imm; self.ax=r; self.set_zs16(r); }
                0x9C => { let f=self.flags; self.push(mem,f); }
                0x9D => { self.flags=self.pop(mem); }
                0x9A => { let off=self.fetch16(mem); let seg=self.fetch16(mem); self.push(mem,self.cs); self.push(mem,self.ip); self.cs=seg; self.ip=off; }
                0xCB => { self.ip=self.pop(mem); self.cs=self.pop(mem); } // RETF
                0xCA => { let imm=self.fetch16(mem); self.ip=self.pop(mem); self.cs=self.pop(mem); self.sp=self.sp.wrapping_add(imm); }
                0xC4 => { let modrm=self.fetch8(mem); let reg=(modrm>>3)&7; let (seg,off)=self.rm_addr(mem,modrm); let v=self.mem16(mem,seg,off); let s=self.mem16(mem,seg,off.wrapping_add(2)); self.set_reg16(reg,v); self.es=s; }
                0xC5 => { let modrm=self.fetch8(mem); let reg=(modrm>>3)&7; let (seg,off)=self.rm_addr(mem,modrm); let v=self.mem16(mem,seg,off); let s=self.mem16(mem,seg,off.wrapping_add(2)); self.set_reg16(reg,v); self.ds=s; }
                0x8D => { let modrm=self.fetch8(mem); let reg=(modrm>>3)&7; let (_seg,off)=self.rm_addr(mem,modrm); self.set_reg16(reg,off); }
                0x99 => { if self.ax & 0x8000 != 0 { self.dx = 0xFFFF; } else { self.dx = 0; } } // CWD
                0x98 => { let v = (self.ax as u8) as i8 as i16 as u16; self.ax = v; } // CBW
                0xD0 => { let modrm=self.fetch8(mem); let op2=(modrm>>3)&7; self.shift8(mem,modrm,op2,1); }
                0xD1 => { let modrm=self.fetch8(mem); let op2=(modrm>>3)&7; self.shift16(mem,modrm,op2,1); }
                0xD2 => { let modrm=self.fetch8(mem); let op2=(modrm>>3)&7; let cnt=(self.cx&0xFF) as u8; self.shift8(mem,modrm,op2,cnt); }
                0xD3 => { let modrm=self.fetch8(mem); let op2=(modrm>>3)&7; let cnt=(self.cx&0xFF) as u8; self.shift16(mem,modrm,op2,cnt); }
                0xC0 => { let modrm=self.fetch8(mem); let op2=(modrm>>3)&7; let cnt=self.fetch8(mem); self.shift8(mem,modrm,op2,cnt); }
                0xC1 => { let modrm=self.fetch8(mem); let op2=(modrm>>3)&7; let cnt=self.fetch8(mem); self.shift16(mem,modrm,op2,cnt); }
                0xF6 => { let modrm=self.fetch8(mem); let op2=(modrm>>3)&7; let v=self.rm8_get(mem,modrm); match op2 {0=>{let imm=self.fetch8(mem); let r=v&imm; self.set_zs8(r);} 2=>{let r=(!v).wrapping_add(1); self.rm8_set(mem,modrm,r); self.set_zs8(r);} 3=>{let r=(!v).wrapping_add(1); self.rm8_set(mem,modrm,r); self.set_zs8(r);} 4=>{let a=self.ax as u8; let r=(a as u16)*(v as u16); self.ax=r;} 5=>{let r=(a_i8(self.ax) as i16).wrapping_mul(v as i8 as i16); self.ax=r as u16;} 6=>{if v!=0 { let ax=self.ax; let q=ax/(v as u16); let r=ax%(v as u16); self.ax=((r&0xFF)<<8)|(q&0xFF); } else { self.do_int(mem, 0); }} 7=>{if v!=0 { let n=self.ax as i16; let d=v as i8 as i16; if d!=0 { let q=n/d; let r=n%d; self.ax=(((r as u8) as u16)<<8)|((q as u8) as u16); } }} _=>{} } }
                0xF7 => { let modrm=self.fetch8(mem); let op2=(modrm>>3)&7; let v=self.rm16_get(mem,modrm); match op2 {0=>{let imm=self.fetch16(mem); let r=v&imm; self.set_zs16(r);} 2=>{let r=(!v).wrapping_add(1); self.rm16_set(mem,modrm,r); self.set_zs16(r);} 3=>{let r=(!v).wrapping_add(1); self.rm16_set(mem,modrm,r); self.set_zs16(r);} 4=>{let r=(self.ax as u32)*(v as u32); self.ax=r as u16; self.dx=(r>>16) as u16;} 5=>{let r=((self.ax as i16 as i32).wrapping_mul(v as i16 as i32)) as u32; self.ax=r as u16; self.dx=(r>>16) as u16;} 6=>{if v!=0 { let n=((self.dx as u32)<<16)|(self.ax as u32); let q=n/(v as u32); let r=n%(v as u32); self.ax=q as u16; self.dx=r as u16; } else { self.do_int(mem, 0); }} 7=>{if v!=0 { let n=((((self.dx as u16 as i16) as i32) as i64)<<16)|((self.ax as u16) as i32 as i64); let d=v as i16 as i32 as i64; if d!=0 { let q=n/d; let r=n%d; self.ax=q as u16; self.dx=r as u16; } }} _=>{} } }
                0xFE => { let modrm=self.fetch8(mem); let op2=(modrm>>3)&7; let v=self.rm8_get(mem,modrm); match op2 {0=>{let r=v.wrapping_add(1); self.rm8_set(mem,modrm,r); self.set_zs8(r);}1=>{let r=v.wrapping_sub(1); self.rm8_set(mem,modrm,r); self.set_zs8(r);} _=>{} } }
                0xFF => { let modrm=self.fetch8(mem); let op2=(modrm>>3)&7; let v=self.rm16_get(mem,modrm); match op2 {0=>{let r=v.wrapping_add(1); self.rm16_set(mem,modrm,r); self.set_zs16(r);}1=>{let r=v.wrapping_sub(1); self.rm16_set(mem,modrm,r); self.set_zs16(r);}2=>{self.push(mem,self.ip); self.ip=v;}4=>{self.ip=v;}6=>{self.push(mem,v);} _=>{} } }
                0x68 => { let v=self.fetch16(mem); self.push(mem, v); } // PUSH imm16
                0x6A => { let v=self.fetch8(mem) as i8 as i16 as u16; self.push(mem, v); } // PUSH imm8
                0x69 => { let modrm=self.fetch8(mem); let reg=(modrm>>3)&7; let a=self.rm16_get(mem,modrm); let imm=self.fetch16(mem); let r=a.wrapping_mul(imm); self.set_reg16(reg,r); self.set_zs16(r); }
                0x6B => { let modrm=self.fetch8(mem); let reg=(modrm>>3)&7; let a=self.rm16_get(mem,modrm); let imm=self.fetch8(mem) as i8 as i16 as u16; let r=a.wrapping_mul(imm); self.set_reg16(reg,r); self.set_zs16(r); }
                0xD8..=0xDF => { self.exec_fpu(mem, op); }
                // --- ALU con carry (ADC/SBB) ---
                0x10 => { let modrm=self.fetch8(mem); let reg=(modrm>>3)&7; let v=self.get_reg8(reg); let a=self.rm8_get(mem,modrm); let c=(self.flags&1) as u8; let r=a.wrapping_add(v).wrapping_add(c); self.rm8_set(mem,modrm,r); self.set_zs8(r); self.set_addf8(a,v,r,c); }
                0x11 => { let modrm=self.fetch8(mem); let reg=(modrm>>3)&7; let v=self.get_reg16(reg); let a=self.rm16_get(mem,modrm); let c=self.flags&1; let r=a.wrapping_add(v).wrapping_add(c); self.rm16_set(mem,modrm,r); self.set_zs16(r); self.set_addf16(a,v,r,c); }
                0x12 => { let modrm=self.fetch8(mem); let reg=(modrm>>3)&7; let v=self.rm8_get(mem,modrm); let a=self.get_reg8(reg); let c=(self.flags&1) as u8; let r=a.wrapping_add(v).wrapping_add(c); self.set_reg8(reg,r); self.set_zs8(r); self.set_addf8(a,v,r,c); }
                0x13 => { let modrm=self.fetch8(mem); let reg=(modrm>>3)&7; let v=self.rm16_get(mem,modrm); let a=self.get_reg16(reg); let c=self.flags&1; let r=a.wrapping_add(v).wrapping_add(c); self.set_reg16(reg,r); self.set_zs16(r); self.set_addf16(a,v,r,c); }
                0x14 => { let imm=self.fetch8(mem); let a=self.ax as u8; let c=(self.flags&1) as u8; let r=a.wrapping_add(imm).wrapping_add(c); self.ax=(self.ax&0xFF00)|(r as u16); self.set_zs8(r); self.set_addf8(a,imm,r,c); }
                0x15 => { let imm=self.fetch16(mem); let a=self.ax; let c=self.flags&1; let r=a.wrapping_add(imm).wrapping_add(c); self.ax=r; self.set_zs16(r); self.set_addf16(a,imm,r,c); }
                0x18 => { let modrm=self.fetch8(mem); let reg=(modrm>>3)&7; let v=self.get_reg8(reg); let a=self.rm8_get(mem,modrm); let c=(self.flags&1) as u8; let r=a.wrapping_sub(v).wrapping_sub(c); self.rm8_set(mem,modrm,r); self.set_zs8(r); self.set_subf8(a,v,r,c); }
                0x19 => { let modrm=self.fetch8(mem); let reg=(modrm>>3)&7; let v=self.get_reg16(reg); let a=self.rm16_get(mem,modrm); let c=self.flags&1; let r=a.wrapping_sub(v).wrapping_sub(c); self.rm16_set(mem,modrm,r); self.set_zs16(r); self.set_subf16(a,v,r,c); }
                0x1A => { let modrm=self.fetch8(mem); let reg=(modrm>>3)&7; let v=self.rm8_get(mem,modrm); let a=self.get_reg8(reg); let c=(self.flags&1) as u8; let r=a.wrapping_sub(v).wrapping_sub(c); self.set_reg8(reg,r); self.set_zs8(r); self.set_subf8(a,v,r,c); }
                0x1B => { let modrm=self.fetch8(mem); let reg=(modrm>>3)&7; let v=self.rm16_get(mem,modrm); let a=self.get_reg16(reg); let c=self.flags&1; let r=a.wrapping_sub(v).wrapping_sub(c); self.set_reg16(reg,r); self.set_zs16(r); self.set_subf16(a,v,r,c); }
                0x1C => { let imm=self.fetch8(mem); let a=self.ax as u8; let c=(self.flags&1) as u8; let r=a.wrapping_sub(imm).wrapping_sub(c); self.ax=(self.ax&0xFF00)|(r as u16); self.set_zs8(r); self.set_subf8(a,imm,r,c); }
                0x1D => { let imm=self.fetch16(mem); let a=self.ax; let c=self.flags&1; let r=a.wrapping_sub(imm).wrapping_sub(c); self.ax=r; self.set_zs16(r); self.set_subf16(a,imm,r,c); }
                // --- TEST / XCHG r/m ---
                0x84 => { let modrm=self.fetch8(mem); let v=self.rm8_get(mem,modrm); let r=self.get_reg8((modrm>>3)&7); self.set_zs8(v&r); }
                0x85 => { let modrm=self.fetch8(mem); let v=self.rm16_get(mem,modrm); let r=self.get_reg16((modrm>>3)&7); self.set_zs16(v&r); }
                0x86 => { let modrm=self.fetch8(mem); let reg=(modrm>>3)&7; let a=self.rm8_get(mem,modrm); let b=self.get_reg8(reg); self.rm8_set(mem,modrm,b); self.set_reg8(reg,a); }
                0x87 => { let modrm=self.fetch8(mem); let reg=(modrm>>3)&7; let a=self.rm16_get(mem,modrm); let b=self.get_reg16(reg); self.rm16_set(mem,modrm,b); self.set_reg16(reg,a); }
                // --- PUSHA/POPA ---
                0x60 => { let sp0=self.sp; for v in [self.ax,self.cx,self.dx,self.bx,sp0,self.bp,self.si,self.di] { self.push(mem,v); } }
                0x61 => { self.di=self.pop(mem); self.si=self.pop(mem); self.bp=self.pop(mem); let _=self.pop(mem); self.bx=self.pop(mem); self.dx=self.pop(mem); self.cx=self.pop(mem); self.ax=self.pop(mem); }
                // --- POP r/m16 ---
                0x8F => { let modrm=self.fetch8(mem); let v=self.pop(mem); self.rm16_set(mem,modrm,v); }
                // --- banderas / BCD / varios ---
                0x9B => {} // WAIT/FWAIT (noop sin FPU)
                0x9E => { self.flags = (self.flags & 0xFF00) | ((self.ax>>8) & 0xFF); } // SAHF
                0x9F => { self.ax = (self.ax & 0x00FF) | ((((self.flags as u8) | 0x02) as u16) << 8); } // LAHF
                0xD4 => { let base=self.fetch8(mem); if base!=0 { let al=self.ax as u8; let ah=al/base; let al2=al%base; self.ax=((ah as u16)<<8)|(al2 as u16); } } // AAM
                0xD5 => { let base=self.fetch8(mem); let al=self.ax as u8; let ah=(self.ax>>8) as u8; let v=ah.wrapping_mul(base).wrapping_add(al); self.ax=v as u16; self.set_zs8(v); } // AAD
                0xD7 => { let addr=((self.ds as usize)<<4)+self.bx as usize+self.ax as usize; self.ax=(self.ax&0xFF00)|(mem[addr] as u16); } // XLATB
                0xCF => { self.ip=self.pop(mem); self.cs=self.pop(mem); self.flags=self.pop(mem); } // IRET
                0xEA => { let off=self.fetch16(mem); let seg=self.fetch16(mem); self.ip=off; self.cs=seg; } // JMP far
                0x9A => { let off=self.fetch16(mem); let seg=self.fetch16(mem); self.push(mem,self.cs); self.push(mem,self.ip); self.cs=seg; self.ip=off; } // CALL far
                0xC4 => { let modrm=self.fetch8(mem); let reg=(modrm>>3)&7; let off=self.rm16_get(mem,modrm); let seg=self.mem16(mem,self.ds,off.wrapping_add(2)); self.set_reg16(reg,off); self.es=seg; } // LES
                0xC5 => { let modrm=self.fetch8(mem); let reg=(modrm>>3)&7; let off=self.rm16_get(mem,modrm); let seg=self.mem16(mem,self.ds,off.wrapping_add(2)); self.set_reg16(reg,off); self.ds=seg; } // LDS
                0xE0 => { let rel=self.fetch8(mem) as i8; self.cx=self.cx.wrapping_sub(1); if self.cx!=0 && !self.zf() { self.ip=self.ip.wrapping_add(rel as u16); } } // LOOPNE
                0xE1 => { let rel=self.fetch8(mem) as i8; self.cx=self.cx.wrapping_sub(1); if self.cx!=0 && self.zf() { self.ip=self.ip.wrapping_add(rel as u16); } } // LOOPE
                // --- opcodes 8086 clasicos que faltaban ---
                0x27 => { // DAA
                    let mut al = self.ax as u8;
                    let mut cf = (self.flags & 1) != 0;
                    let mut af = (self.flags & 0x10) != 0;
                    if (al & 0x0F) > 9 || af { al = al.wrapping_add(6); af = true; } else { af = false; }
                    if al > 0x9F || cf { al = al.wrapping_add(0x60); cf = true; } else { cf = false; }
                    self.ax = (self.ax & 0xFF00) | al as u16;
                    self.flags = (self.flags & !(1 | 0x10)) | if cf {1} else {0} | if af {0x10} else {0};
                    self.set_zs8(al);
                }
                0x37 => { // AAA
                    let mut al = self.ax as u8; let ah = (self.ax >> 8) as u8;
                    if (al & 0x0F) > 9 || (self.flags & 0x10) != 0 {
                        al = al.wrapping_add(6); self.ax = (((ah.wrapping_add(1)) as u16) << 8) | (al as u16 & 0x0F);
                        self.flags |= 0x10 | 1;
                    } else { self.ax = ((ah as u16) << 8) | (al as u16 & 0x0F); self.flags &= !(0x10 | 1); }
                }
                0x3F => { // AAS
                    let mut al = self.ax as u8; let ah = (self.ax >> 8) as u8;
                    if (al & 0x0F) > 9 || (self.flags & 0x10) != 0 {
                        al = al.wrapping_sub(6); self.ax = (((ah.wrapping_sub(1)) as u16) << 8) | (al as u16 & 0x0F);
                        self.flags |= 0x10 | 1;
                    } else { self.ax = ((ah as u16) << 8) | (al as u16 & 0x0F); self.flags &= !(0x10 | 1); }
                }
                0xCC => { self.do_int(mem, 3); } // INT3
                0xCE => { if (self.flags & 0x0800) != 0 { self.do_int(mem, 4); } } // INTO
                0xD6 => { self.ax = (self.ax & 0xFF00) | if (self.flags & 1) != 0 { 0xFF } else { 0 }; } // SALC
                0xF5 => { self.flags ^= 1; } // CMC
                0xCA => { let imm=self.fetch16(mem); self.ip=self.pop(mem); self.cs=self.pop(mem); self.sp=self.sp.wrapping_add(imm); } // RETF imm16
                0xE4 => { let port=self.fetch8(mem) as u16; let v=io_in8(port); self.ax=(self.ax&0xFF00)|v as u16; }
                0xE5 => { let port=self.fetch8(mem) as u16; let v=io_in16(port); self.ax=v; }
                0xE6 => { let _port=self.fetch8(mem); }
                0xE7 => { let _port=self.fetch8(mem); }
                0xEC => { let port=self.dx; let v=io_in8(port); self.ax=(self.ax&0xFF00)|v as u16; }
                0xED => { let port=self.dx; let v=io_in16(port); self.ax=v; }
                0xEE => {}
                0xEF => {}
                _ => {
                    static mut OP_N: u32 = 0;
                    unsafe {
                        if OP_N < 30 {
                            let mut s=SerialPort::com1();
                            if op == 0x66 || op == 0x67 {
                                let _=writeln!(s, "[emu86] OP {:02X} (prefijo 386/32-bit) no soportado: este programa requiere DOS extender/DPMI (ej. DOS4GW). No ejecutable en emu86. CS:IP={:04X}:{:04X}", op, self.cs, self.ip.wrapping_sub(1));
                            } else {
                                let _=writeln!(s, "[emu86] OP {:02X} no soportado en CS:IP={:04X}:{:04X}", op, self.cs, self.ip.wrapping_sub(1));
                            }
                            OP_N+=1;
                        }
                    }
                    self.fault = true;
                    self.halted = true;
                }
            }
            // REP: repetir la operacion de cadena mientras CX!=0 (y ZF segun REPE/REPNE)
            if let Some(rp) = rep {
                if matches!(op, 0xA4|0xA5|0xA6|0xA7|0xAA|0xAB|0xAC|0xAD|0xAE|0xAF) {
                    self.cx = self.cx.wrapping_sub(1);
                    let cmpz = matches!(op, 0xA6|0xA7|0xAE|0xAF);
                    let cont = if !cmpz { true } else if rp == 0xF3 { self.zf() } else { !self.zf() };
                    if self.cx != 0 && cont { self.ip = op_ip; self.rep_next = Some(rp); }
                }
            }
            self.seg_ov = None;
        }
        if !self.halted && steps >= max_steps {
            unsafe { let mut s=SerialPort::com1(); let _=writeln!(s, "[emu86] limite de pasos CS:IP={:04X}:{:04X} DS={:04X}", self.cs, self.ip, self.ds); }
        }
        if exetrace_on() && self.halted {
            unsafe {
                let mut s = SerialPort::com1();
                let n = RING_N;
                let start = if n > 512 { n - 512 } else { 0 };
                for k in start..n {
                    let r = &RING[k & 511];
                    let _ = writeln!(s, "RG {:04X}:{:04X} AX={:04X} BX={:04X} CX={:04X} DX={:04X} SI={:04X} DI={:04X} BP={:04X} SP={:04X} DS={:04X} ES={:04X} SS={:04X}",
                        r[0],r[1],r[2],r[3],r[4],r[5],r[6],r[7],r[8],r[9],r[10],r[11],r[12]);
                }
            }
        }
    }
}

static mut EMU_MEM: [u8; MEM_SIZE] = [0; MEM_SIZE];
static mut EXETRACE: u8 = 0; // 0 sin inicializar, 1 off, 2 on
fn exetrace_on() -> bool { unsafe { if EXETRACE == 0 { EXETRACE = if crate::boot::cmdline_has(b"exetrace=1") { 2 } else { 1 }; } EXETRACE == 2 } }
static mut RING: [[u16;13]; 512] = [[0;13]; 512];
static mut FLAGS_LOG: [u16; 512] = [0; 512];
static mut RING_N: usize = 0;
static mut TEXT_ROW: usize = 0;
static mut TEXT_COL: usize = 0;

fn io_in8(port: u16) -> u8 {
    match port {
        0x60 => pop_dos_key().unwrap_or(0),        // teclado
        0x64 => if peek_dos_key().is_some() { 0x01 } else { 0x00 }, // status 8042
        0x3DA => { unsafe { VGA_TOG ^= 0x09; VGA_TOG } } // estado VGA (retrace alterno)
        _ => 0,
    }
}
fn io_in16(port: u16) -> u16 { io_in8(port) as u16 | ((io_in8(port.wrapping_add(1)) as u16) << 8) }
static mut VGA_TOG: u8 = 0;

static mut ANSI_STATE: u8 = 0;

fn clear_text_screen(mem:&mut [u8; MEM_SIZE], attr:u8) {
    for r in 0..25 { for c in 0..80 { let o=0xB8000+(r*80+c)*2; mem[o]=b' '; mem[o+1]=attr; } }
}

fn teletype(mem:&mut [u8; MEM_SIZE], ch:u8, attr:u8) {
    unsafe {
        // secuencias ANSI (como ANSI.SYS): se consumen, no se muestran
        if ANSI_STATE != 0 {
            if (0x40..=0x7E).contains(&ch) {
                match ch {
                    b'J' => { clear_text_screen(mem, attr); TEXT_ROW = 0; TEXT_COL = 0; }
                    b'K' => { for c in 0..80 { let o=0xB8000+(TEXT_ROW*80+c)*2; mem[o]=b' '; } }
                    b'H' | b'f' => { TEXT_ROW = 0; TEXT_COL = 0; }
                    _ => {}
                }
                ANSI_STATE = 0;
            }
            return;
        }
        if ch == 0x1B { ANSI_STATE = 1; return; }
        match ch {
            b'\r' => TEXT_COL = 0,
            b'\n' => { TEXT_COL = 0; TEXT_ROW += 1; }
            8 => { if TEXT_COL > 0 { TEXT_COL -= 1; } }
            _ => {
                let off = 0xB8000 + (TEXT_ROW*80 + TEXT_COL)*2;
                mem[off] = ch; mem[off+1] = attr;
                TEXT_COL += 1; if TEXT_COL >= 80 { TEXT_COL = 0; TEXT_ROW += 1; }
            }
        }
        if TEXT_ROW >= 25 { text_scroll(mem, 1, 0x07); TEXT_ROW = 24; }
    }
}

fn text_scroll(mem:&mut [u8; MEM_SIZE], rows:usize, attr:u8) {
    let n = rows.max(1).min(25);
    for r in 0..(25-n) {
        for c in 0..80 {
            let src = 0xB8000 + ((r+n)*80 + c)*2;
            let dst = 0xB8000 + (r*80 + c)*2;
            mem[dst]=mem[src]; mem[dst+1]=mem[src+1];
        }
    }
    for r in (25-n)..25 {
        for c in 0..80 {
            let dst = 0xB8000 + (r*80 + c)*2;
            mem[dst]=b' '; mem[dst+1]=attr;
        }
    }
}

/// Vuelca la pantalla de texto 80x25 (0xB8000) como lineas de texto.
pub fn take_text_screen(out:&mut [u8]) -> usize {
    unsafe {
        let mem = &*core::ptr::addr_of!(EMU_MEM);
        let mut n=0usize;
        let mut last=0usize;
        for row in 0..25 {
            let mut len=80usize;
            while len>0 {
                let ch = mem[0xB8000 + (row*80 + len-1)*2];
                if ch==b' ' || ch==0 { len-=1; } else { break; }
            }
            for col in 0..len {
                let ch = mem[0xB8000 + (row*80 + col)*2];
                let c = crate::input::keymap::cp437_to_char(ch);
                let mut ub = [0u8; 4];
                let us = c.encode_utf8(&mut ub).len();
                for k in 0..us { if n<out.len() { out[n]=ub[k]; n+=1; } }
            }
            if n<out.len() { out[n]=b'\n'; n+=1; }
            if len>0 { last=n; }
        }
        last
    }
}

/// Carga y ejecuta una imagen MZ .EXE.
fn prepare_exe(image: &[u8]) -> Option<Cpu8086> {
    unsafe { let mem = &mut *core::ptr::addr_of_mut!(EMU_MEM); for b in mem.iter_mut() { *b = 0; } }
    prepare_exe_at(image, 0x1000, true)
}

/// Carga un EXE en `load_seg` (PSP en load_seg-0x10) sin borrar toda la memoria.
fn prepare_exe_at(image: &[u8], load_seg: u16, top: bool) -> Option<Cpu8086> {
    if image.len() < 0x1C { return None; }
    let sig = u16::from_le_bytes([image[0], image[1]]);
    if sig != 0x5A4D && sig != 0x4D5A { return None; }
    let pages = u16::from_le_bytes([image[4], image[5]]) as usize;
    let bytes_last = u16::from_le_bytes([image[2], image[3]]) as usize;
    let reloc_count = u16::from_le_bytes([image[6], image[7]]) as usize;
    let header_paras = u16::from_le_bytes([image[8], image[9]]) as usize;
    let ss_init = u16::from_le_bytes([image[0x0E], image[0x0F]]);
    let sp_init = u16::from_le_bytes([image[0x10], image[0x11]]);
    let ip_init = u16::from_le_bytes([image[0x14], image[0x15]]);
    let cs_init = u16::from_le_bytes([image[0x16], image[0x17]]);
    let reloc_off = u16::from_le_bytes([image[0x18], image[0x19]]) as usize;

    let mut file_size = pages * 512;
    if bytes_last != 0 { file_size = file_size.saturating_sub(512).saturating_add(bytes_last); }
    if file_size > image.len() { file_size = image.len(); }
    let header_size = header_paras * 16;
    if header_size > file_size { return None; }

    let load_addr = (load_seg as usize) << 4;
    let prog = &image[header_size..file_size];
    if load_addr + prog.len() >= MEM_SIZE { return None; }

    unsafe {
        let mem = &mut *core::ptr::addr_of_mut!(EMU_MEM);
        mem[load_addr..load_addr+prog.len()].copy_from_slice(prog);

        // Reubicaciones
        for i in 0..reloc_count {
            let off = reloc_off + i * 4;
            if off + 4 > image.len() { break; }
            let r_off = u16::from_le_bytes([image[off], image[off+1]]) as usize;
            let r_seg = u16::from_le_bytes([image[off+2], image[off+3]]) as usize;
            let phys = ((r_seg << 4) + r_off + load_addr) & 0xFFFFF;
            if phys + 2 > MEM_SIZE { continue; }
            let val = u16::from_le_bytes([mem[phys], mem[phys+1]]);
            let patched = val.wrapping_add(load_seg);
            mem[phys] = patched as u8;
            mem[phys+1] = (patched >> 8) as u8;
        }

        // PSP minimo en segmento anterior (simplificado)
        let psp_seg = load_seg.wrapping_sub(0x10);
        let psp = ((psp_seg as usize) << 4) & 0xFFFFF;
        mem[psp] = 0xCD; mem[psp+1] = 0x20;
        mem[psp + 0x80] = 0; mem[psp + 0x81] = 0x0D; // cmd tail vacio
        mem[psp + 0x2C] = 0; mem[psp + 0x2D] = 0; // env seg
        // IVT/BDA solo en la carga de nivel superior (compartidas por procesos)
        if top {
            mem[0xFFFF0] = 0xCF;
            for v in 0..256usize {
                mem[v*4]=0; mem[v*4+1]=0; mem[v*4+2]=0xFF; mem[v*4+3]=0xFF;
            }
            bda_init(mem);
        }
        // PSP:0Ah (direccion de terminacion, INT 22h) -> PSP:0 (INT 20h)
        mem[psp + 0x0A] = 0; mem[psp + 0x0B] = 0;
        mem[psp + 0x0C] = psp_seg as u8; mem[psp + 0x0D] = (psp_seg >> 8) as u8;
        // PSP:02h top of memory (segmento), PSP:16h padre, PSP:18h JFT, PSP:2Ch entorno,
        // PSP:50h stub "CALL FAR DOS" = INT 21h ; RETF
        mem[psp + 0x02] = 0xFF; mem[psp + 0x03] = 0x9F; // 0x9FFF
        mem[psp + 0x16] = psp_seg as u8; mem[psp + 0x17] = (psp_seg >> 8) as u8;
        mem[psp + 0x18] = 0; mem[psp + 0x19] = 1; mem[psp + 0x1A] = 2;
        let env_seg = psp_seg.wrapping_sub(0x10);
        mem[((env_seg as usize) << 4) & 0xFFFFF] = 0; // entorno vacio (termina en 0)
        mem[psp + 0x2C] = env_seg as u8; mem[psp + 0x2D] = (env_seg >> 8) as u8;
        mem[psp + 0x50] = 0xCD; mem[psp + 0x51] = 0x21; mem[psp + 0x52] = 0xCB;

        let mut cpu = Cpu8086::new();
        cpu.cs = load_seg.wrapping_add(cs_init);
        cpu.ip = ip_init;
        cpu.ss = load_seg.wrapping_add(ss_init);
        cpu.sp = sp_init;
        cpu.ds = psp_seg;
        cpu.es = psp_seg;
        LAST_PSP = psp;
        Some(cpu)
    }
}

// --- sesion interactiva: ejecucion por rodajas, teclado DOS y pantalla ---
struct Session { cpu: Cpu8086 }
static mut SESSION: Option<Session> = None;

static mut KQ: [u8; 64] = [0; 64];
static mut KH: usize = 0;
static mut KT: usize = 0;

pub fn session_active() -> bool { unsafe { SESSION.is_some() } }
pub fn stop_session() { unsafe { SESSION = None; } }

/// Encola un caracter ya traducido por el layout de teclado (CP437).
pub fn push_dos_char(ch: char) {
    let b = crate::input::keymap::char_to_cp437_byte(ch);
    unsafe { let n = (KH + 1) % 64; if n != KT { KQ[KH] = b; KH = n; } }
}
fn peek_dos_key() -> Option<u8> { unsafe { if KH == KT { None } else { Some(KQ[KT]) } } }
fn pop_dos_key() -> Option<u8> { unsafe { let k = peek_dos_key()?; KT = (KT + 1) % 64; Some(k) } }
/// Codigo de scancode aproximado para el BIOS (AH) segun el caracter ASCII.
fn scan_of(c: u8) -> u8 {
    match c {
        13 => 0x1C, 27 => 0x01, 8 => 0x0E, 9 => 0x0F, 32 => 0x39,
        _ => 0,
    }
}

/// Segmento de area de sistema del DOS emulado (para estructuras que el
/// kernel devuelve por puntero a los programas: DPB, List of Lists...).
pub const SCRATCH_SEG: u16 = 0x0060;
pub fn poke_linear(addr: usize, data: &[u8]) {
    unsafe { let mem = &mut *core::ptr::addr_of_mut!(EMU_MEM); for (i, b) in data.iter().enumerate() { mem[(addr + i) & 0xFFFFF] = *b; } }
}

static mut LAST_PSP: usize = 0;

/// Escribe la cola de comando (argumentos) en el PSP del programa cargado.
pub fn set_cmd_tail(args: &str) {
    unsafe {
        let psp = LAST_PSP;
        let mem = &mut *core::ptr::addr_of_mut!(EMU_MEM);
        let bytes = args.as_bytes();
        let n = core::cmp::min(bytes.len(), 126);
        mem[psp + 0x80] = n as u8;
        for i in 0..n { mem[psp + 0x81 + i] = bytes[i]; }
        mem[psp + 0x81 + n] = 0x0D;
    }
}

/// Carga una imagen en memoria y deja la CPU lista (sin ejecutar).
pub fn start_image(image: &[u8]) -> bool {
    if session_active() { return false; }
    let is_mz = image.len() >= 2 && matches!(u16::from_le_bytes([image[0], image[1]]), 0x5A4D | 0x4D5A);
    let cpu = if is_mz {
        match prepare_exe(image) { Some(c) => c, None => return false }
    } else {
        prepare_com(image)
    };
    unsafe { TEXT_ROW = 0; TEXT_COL = 0; SESSION_STEPS = 0; SESSION_DUMPED = false; SESSION = Some(Session { cpu }); }
    true
}

/// Ejecuta hasta `steps` instrucciones. 0=ejecutando, 1=terminado, 2=fallo.
static mut SESSION_STEPS: usize = 0;
static mut SESSION_DUMPED: bool = false;

pub fn step_slice(steps: usize) -> u8 {
    unsafe {
        let mem = &mut *core::ptr::addr_of_mut!(EMU_MEM);
        let s = match SESSION.as_mut() { Some(s) => s, None => return 1 };
        SESSION_STEPS += steps;
        if exetrace_on() && SESSION_STEPS >= 600_000 && !SESSION_DUMPED {
            SESSION_DUMPED = true;
            let mut sp = SerialPort::com1();
            let n = RING_N;
            let start = if n > 128 { n - 128 } else { 0 };
            for k in start..n {
                let r = &RING[k & 511];
                let _ = writeln!(sp, "RS {:04X}:{:04X} AX={:04X} BX={:04X} CX={:04X} DX={:04X} SI={:04X} DI={:04X} BP={:04X} SP={:04X} DS={:04X} ES={:04X}",
                    r[0],r[1],r[2],r[3],r[4],r[5],r[6],r[7],r[8],r[9],r[10],r[11]);
            }
            let tw = u16::from_le_bytes([mem[0x2B0BC], mem[0x2B0BD]]);
            let _ = writeln!(sp, "TABLA@2B0BC={:04X} instr@2900B={:02X} {:02X} {:02X} {:02X} {:02X}", tw,
                mem[0x2900B],mem[0x2900C],mem[0x2900D],mem[0x2900E],mem[0x2900F]);
        }
        s.cpu.run(mem, steps);
        if s.cpu.halted {
            let st = if s.cpu.fault { 2 } else { 1 };
            if exetrace_on() {
                let mut sp = SerialPort::com1();
                let n = RING_N;
                let start = if n > 160 { n - 160 } else { 0 };
                for k in start..n {
                    let r = &RING[k & 511];
                    let _ = writeln!(sp, "RE {:04X}:{:04X} AX={:04X} BX={:04X} CX={:04X} DX={:04X} SI={:04X} DI={:04X} BP={:04X} SP={:04X} DS={:04X} ES={:04X} SS={:04X} FL={:04X}",
                        r[0],r[1],r[2],r[3],r[4],r[5],r[6],r[7],r[8],r[9],r[10],r[11],r[12], unsafe { FLAGS_LOG[(RING_N - n + k) & 511] });
                }
            }
            SESSION = None;
            st
        } else { 0 }
    }
}

/// Ejecuta imagen DOS detectando COM o EXE MZ.
pub fn run_dos_image(image: &[u8]) -> bool {
    if image.len() >= 2 {
        let sig = u16::from_le_bytes([image[0], image[1]]);
        if sig == 0x5A4D || sig == 0x4D5A { return run_exe(image); }
    }
    run_com(image)
}

/// BIOS Data Area minima como un PC real (equipment word, memoria, video...).
fn bda_init(mem: &mut [u8; MEM_SIZE]) {
    let w = |mem: &mut [u8; MEM_SIZE], a: usize, v: u16| { mem[a]=(v&0xFF) as u8; mem[a+1]=(v>>8) as u8; };
    w(mem, 0x410, 0x0021);       // equipment: color 80x25 + floppy
    w(mem, 0x413, 640);          // KB de memoria base
    w(mem, 0x449, 0x0003);       // modo de video 3
    w(mem, 0x44A, 80);           // columnas
    w(mem, 0x44C, 0x1000);       // tamano pagina
    w(mem, 0x44E, 0x0000);       // pagina activa
    w(mem, 0x450, 0x0000);       // cursor
    w(mem, 0x460, 0x0007);       // cursor shape
    w(mem, 0x463, 0x03D4);       // CRTC port
    w(mem, 0x465, 0x0029);       // modo CRT
    w(mem, 0x46C, 0x0000);       // timer ticks
    w(mem, 0x472, 0x1234);       // reset word (warm boot)
    w(mem, 0x475, 1);            // numero de discos duros
}
fn prepare_com(image: &[u8]) -> Cpu8086 {
    unsafe {
        let mem = &mut *core::ptr::addr_of_mut!(EMU_MEM);
        for b in mem.iter_mut() { *b = 0; }
        let len = core::cmp::min(image.len(), MEM_SIZE - 0x100);
        mem[0x100..0x100+len].copy_from_slice(&image[..len]);
        // PSP minimo en 0x0000 (para .COM simples)
        mem[0] = 0xCD; mem[1] = 0x20; // INT 20h
        mem[0x80] = 0; mem[0x81] = 0x0D;
        bda_init(mem);
        let mut cpu = Cpu8086::new();
        cpu.cs=0; cpu.ds=0; cpu.es=0; cpu.ss=0; cpu.sp=0xFFFE;
        LAST_PSP = 0;
        cpu
    }
}

/// Ejecuta una imagen .COM (cargada en offset 0x100) y devuelve cuando termina.
pub fn run_com(image: &[u8]) -> bool {
    let mut cpu = prepare_com(image);
    let mem = unsafe { &mut *core::ptr::addr_of_mut!(EMU_MEM) };
    cpu.run(mem, 200_000);
    cpu.halted && !cpu.fault
}

/// Ejecuta un EXE MZ de forma sincrona.
pub fn run_exe(image: &[u8]) -> bool {
    let mut cpu = match prepare_exe(image) { Some(c) => c, None => return false };
    let mem = unsafe { &mut *core::ptr::addr_of_mut!(EMU_MEM) };
    cpu.run(mem, 500_000);
    cpu.halted && !cpu.fault
}
