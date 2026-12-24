//! Intérprete 386 (real + protected) para DOS4GW/LE (no_std).

use super::regs::{Cpu386, SegDesc};
use super::mem::LinearMem;
use crate::arch::serial::SerialPort;
use core::fmt::Write;

const ES: u8 = 0; const CS: u8 = 1; const SS: u8 = 2; const DS: u8 = 3; const FS: u8 = 4; const GS: u8 = 5;

#[derive(Clone, Copy, Debug)]
pub enum StopReason { Halt, Fault, Int(u8), Hlt }

pub struct CpuRunner {
    pub cpu: Cpu386,
    pub mem: LinearMem,
    pub steps: u64,
}

#[inline] fn modrm(b:u8)->(u8,u8,u8){ ((b>>6)&3, (b>>3)&7, b&7) }

impl CpuRunner {
    pub fn new() -> Self { Self { cpu: Cpu386::new_real(), mem: LinearMem::new(), steps: 0 } }

    #[inline] fn lin(&self, seg: u8, off: u32) -> u32 { self.mem.linear(&self.cpu, seg, off) }
    #[inline] fn rd8(&self, seg: u8, off: u32) -> u8 { self.mem.read_u8(self.lin(seg, off)) }
    #[inline] fn rd16(&self, seg: u8, off: u32) -> u16 { self.mem.read_u16(self.lin(seg, off)) }
    #[inline] fn rd32(&self, seg: u8, off: u32) -> u32 { self.mem.read_u32(self.lin(seg, off)) }
    #[inline] fn wr8(&mut self, seg: u8, off: u32, v: u8) { let a=self.lin(seg,off); self.mem.write_u8(a,v); }
    #[inline] fn wr16(&mut self, seg: u8, off: u32, v: u16) { let a=self.lin(seg,off); self.mem.write_u16(a,v); }
    #[inline] fn wr32(&mut self, seg: u8, off: u32, v: u32) { let a=self.lin(seg,off); self.mem.write_u32(a,v); }

    #[inline] fn fetch8(&mut self) -> u8 { let v=self.rd8(CS, self.cpu.eip); self.cpu.eip = self.cpu.eip.wrapping_add(1); v }
    #[inline] fn fetch16(&mut self) -> u16 { let lo=self.fetch8() as u16; let hi=self.fetch8() as u16; lo | (hi<<8) }
    #[inline] fn fetch32(&mut self) -> u32 { let lo=self.fetch16() as u32; let hi=self.fetch16() as u32; lo | (hi<<16) }

    fn push16(&mut self, v:u16){ self.cpu.esp = (self.cpu.esp & 0xFFFF_0000) | ((self.cpu.esp as u16).wrapping_sub(2) as u32); let off=self.cpu.esp & 0xFFFF; self.wr16(SS, off, v); }
    fn pop16(&mut self) -> u16 { let off=self.cpu.esp & 0xFFFF; let v=self.rd16(SS, off); self.cpu.esp = (self.cpu.esp & 0xFFFF_0000) | ((self.cpu.esp as u16).wrapping_add(2) as u32); v }
    fn push32s(&mut self, v:u32){ self.cpu.esp = self.cpu.esp.wrapping_sub(4); let off=self.cpu.esp; self.wr32(SS, off, v); }
    fn pop32s(&mut self) -> u32 { let off=self.cpu.esp; let v=self.rd32(SS, off); self.cpu.esp = self.cpu.esp.wrapping_add(4); v }

    fn push_val(&mut self, v:u32, op32:bool){ if op32 || self.cpu.pe() && self.cpu.ss.desc.is_32 { if op32 { self.push32s(v);} else { self.push16(v as u16);} } else if op32 { self.push32s(v);} else { self.push16(v as u16);} }
    fn pop_val(&mut self, op32:bool) -> u32 { if op32 { self.pop32s() } else { self.pop16() as u32 } }

    fn ea16(&mut self, modb:u8, rm:u8, seg_ov:Option<u8>) -> (u8,u32) {
        let def_seg = match rm { 2|3 => SS, 6 if modb==0 => DS, _ => DS };
        let seg = seg_ov.unwrap_or(def_seg);
        let base: u16 = match rm {
            0 => (self.cpu.ebx as u16).wrapping_add(self.cpu.esi as u16),
            1 => (self.cpu.ebx as u16).wrapping_add(self.cpu.edi as u16),
            2 => (self.cpu.ebp as u16).wrapping_add(self.cpu.esi as u16),
            3 => (self.cpu.ebp as u16).wrapping_add(self.cpu.edi as u16),
            4 => self.cpu.esi as u16,
            5 => self.cpu.edi as u16,
            6 => if modb==0 { self.fetch16() } else { self.cpu.ebp as u16 },
            _ => self.cpu.ebx as u16,
        };
        let off = match modb {
            0 => base as u32,
            1 => { let d=self.fetch8() as i8 as i16 as u16; base.wrapping_add(d) as u32 },
            _ => { let d=self.fetch16(); base.wrapping_add(d) as u32 },
        };
        (seg, off & 0xFFFF)
    }

    fn ea32(&mut self, modb:u8, rm:u8, seg_ov:Option<u8>) -> (u8,u32) {
        let mut def_seg = DS;
        let mut base: u32;
        if rm == 4 { // SIB
            let sib = self.fetch8();
            let scale = (sib >> 6) & 3;
            let idx = (sib >> 3) & 7;
            let b = sib & 7;
            let index_val = match idx { 4 => 0u32, _ => self.cpu.get_reg32(idx) };
            base = match b {
                5 if modb == 0 => self.fetch32(),
                4 | 5 => { def_seg = SS; self.cpu.get_reg32(b) }
                _ => self.cpu.get_reg32(b),
            };
            if b == 5 && modb != 0 { def_seg = SS; }
            base = base.wrapping_add(index_val << scale);
        } else if rm == 5 && modb == 0 {
            base = self.fetch32();
        } else {
            if rm == 5 { def_seg = SS; }
            base = self.cpu.get_reg32(rm);
        }
        let disp: i32 = match modb { 1 => self.fetch8() as i8 as i32, 2 => self.fetch32() as i32, _ => 0 };
        let seg = seg_ov.unwrap_or(def_seg);
        (seg, base.wrapping_add(disp as u32))
    }

    fn ea(&mut self, modb:u8, rm:u8, addr32:bool, seg_ov:Option<u8>) -> (u8,u32) {
        if addr32 { self.ea32(modb,rm,seg_ov) } else { self.ea16(modb,rm,seg_ov) }
    }

    fn rm8_get(&mut self, modb:u8, rm:u8, addr32:bool, seg:u8) -> u8 {
        if modb==3 { self.cpu.get_reg8(rm) } else { let (s,o)=self.ea(modb,rm,addr32,Some(seg)); self.rd8(s,o) }
    }
    fn rm8_set(&mut self, modb:u8, rm:u8, addr32:bool, seg:u8, v:u8) {
        if modb==3 { self.cpu.set_reg8(rm,v); } else { let (s,o)=self.ea(modb,rm,addr32,Some(seg)); self.wr8(s,o,v); }
    }
    fn rm16_get(&mut self, modb:u8, rm:u8, addr32:bool, seg:u8) -> u16 {
        if modb==3 { self.cpu.get_reg16(rm) } else { let (s,o)=self.ea(modb,rm,addr32,Some(seg)); self.rd16(s,o) }
    }
    fn rm16_set(&mut self, modb:u8, rm:u8, addr32:bool, seg:u8, v:u16) {
        if modb==3 { self.cpu.set_reg16(rm,v); } else { let (s,o)=self.ea(modb,rm,addr32,Some(seg)); self.wr16(s,o,v); }
    }
    fn rm32_get(&mut self, modb:u8, rm:u8, addr32:bool, seg:u8) -> u32 {
        if modb==3 { self.cpu.get_reg32(rm) } else { let (s,o)=self.ea(modb,rm,addr32,Some(seg)); self.rd32(s,o) }
    }
    fn rm32_set(&mut self, modb:u8, rm:u8, addr32:bool, seg:u8, v:u32) {
        if modb==3 { self.cpu.set_reg32(rm,v); } else { let (s,o)=self.ea(modb,rm,addr32,Some(seg)); self.wr32(s,o,v); }
    }

    fn set_logic32(&mut self, v:u32){ self.cpu.set_cf(false); self.cpu.set_of(false); self.cpu.set_zs32(v); }
    fn set_logic16(&mut self, v:u16){ self.cpu.set_cf(false); self.cpu.set_of(false); self.cpu.set_zs16(v); }
    fn set_logic8(&mut self, v:u8){ self.cpu.set_cf(false); self.cpu.set_of(false); self.cpu.set_zs8(v); }

    fn add32(&mut self, a:u32,b:u32,c:bool)->u32{ let r=a as u64 + b as u64 + c as u64; let v=r as u32; self.cpu.set_cf(r>0xFFFF_FFFF); self.cpu.set_of(((a^v)&(b^v)&0x8000_0000)!=0); self.cpu.set_af(((a^b^v)&0x10)!=0); self.cpu.set_zs32(v); v }
    fn sub32(&mut self, a:u32,b:u32,c:bool)->u32{ let bb=b as u64 + c as u64; let r=(a as u64).wrapping_sub(bb); let v=r as u32; self.cpu.set_cf((a as u64) < bb); self.cpu.set_of(((a^b)&(a^v)&0x8000_0000)!=0); self.cpu.set_af(((a^b^v)&0x10)!=0); self.cpu.set_zs32(v); v }
    fn add16(&mut self, a:u16,b:u16,c:bool)->u16{ let r=a as u32 + b as u32 + c as u32; let v=r as u16; self.cpu.set_cf(r>0xFFFF); self.cpu.set_of(((a^v)&(b^v)&0x8000)!=0); self.cpu.set_af(((a^b^v)&0x10)!=0); self.cpu.set_zs16(v); v }
    fn sub16(&mut self, a:u16,b:u16,c:bool)->u16{ let bb=b as u32 + c as u32; let r=(a as u32).wrapping_sub(bb); let v=r as u16; self.cpu.set_cf((a as u32) < bb); self.cpu.set_of(((a^b)&(a^v)&0x8000)!=0); self.cpu.set_af(((a^b^v)&0x10)!=0); self.cpu.set_zs16(v); v }
    fn add8(&mut self,a:u8,b:u8,c:bool)->u8{ let r=a as u16 + b as u16 + c as u16; let v=r as u8; self.cpu.set_cf(r>0xFF); self.cpu.set_of(((a^v)&(b^v)&0x80)!=0); self.cpu.set_af(((a^b^v)&0x10)!=0); self.cpu.set_zs8(v); v }
    fn sub8(&mut self,a:u8,b:u8,c:bool)->u8{ let bb=b as u16 + c as u16; let r=(a as u16).wrapping_sub(bb); let v=r as u8; self.cpu.set_cf((a as u16) < bb); self.cpu.set_of(((a^b)&(a^v)&0x80)!=0); self.cpu.set_af(((a^b^v)&0x10)!=0); self.cpu.set_zs8(v); v }

    pub fn step(&mut self) -> Option<u8> {
        if self.cpu.halted || self.cpu.fault { return None; }
        let mut op32 = self.cpu.cs.desc.is_32;
        let mut addr32 = self.cpu.cs.desc.is_32;
        let mut seg_ov: Option<u8> = None;
        let mut rep: Option<u8> = None;
        let op;
        loop {
            let b = self.fetch8();
            match b {
                0x66 => { op32 = !op32; continue; }
                0x67 => { addr32 = !addr32; continue; }
                0x26 => { seg_ov = Some(ES); continue; }
                0x2E => { seg_ov = Some(CS); continue; }
                0x36 => { seg_ov = Some(SS); continue; }
                0x3E => { seg_ov = Some(DS); continue; }
                0x64 => { seg_ov = Some(FS); continue; }
                0x65 => { seg_ov = Some(GS); continue; }
                0xF2 | 0xF3 => { rep = Some(b); continue; }
                _ => { op = b; break; }
            }
        }
        // REP string ops
        if let Some(rp) = rep {
            let is_str = matches!(op, 0xA4|0xA5|0xA6|0xA7|0xAA|0xAB|0xAC|0xAD|0xAE|0xAF);
            if is_str {
                let mut guard: u32 = 0;
                loop {
                    let cx = if addr32 { self.cpu.ecx } else { (self.cpu.ecx & 0xFFFF) as u32 };
                    if cx == 0 { break; }
                    if addr32 { self.cpu.ecx = self.cpu.ecx.wrapping_sub(1); } else { let c=(self.cpu.ecx as u16).wrapping_sub(1); self.cpu.ecx = (self.cpu.ecx & 0xFFFF_0000) | (c as u32); }
                    if let Some(intn) = self.exec_op(op, op32, addr32, seg_ov, None) { return Some(intn); }
                    if self.cpu.halted || self.cpu.fault { return None; }
                    let is_cmp = matches!(op, 0xA6|0xA7|0xAE|0xAF);
                    if is_cmp {
                        if rp == 0xF3 && !self.cpu.zf() { break; } // REPE/REPZ
                        if rp == 0xF2 && self.cpu.zf() { break; }  // REPNE/REPNZ
                    }
                    guard += 1;
                    if guard > 0x40000 { break; } // safety
                }
                self.steps += 1;
                return None;
            }
        }
        self.exec_op(op, op32, addr32, seg_ov, rep)
    }

    fn exec_op(&mut self, op:u8, op32:bool, addr32:bool, seg_ov:Option<u8>, rep:Option<u8>) -> Option<u8> {
        let seg = seg_ov.unwrap_or(DS);
        macro_rules! jcc { ($cond:expr) => {{ let rel=self.fetch8() as i8 as i32; if $cond { if op32 { self.cpu.eip = self.cpu.eip.wrapping_add(rel as u32); } else { self.cpu.eip = (self.cpu.eip as u16).wrapping_add(rel as u16) as u32; } } }}; }
        match op {
            0x90 => {}
            0xF8 => self.cpu.set_cf(false),
            0xF9 => self.cpu.set_cf(true),
            0xFC => self.cpu.eflags &= !0x400,
            0xFD => self.cpu.eflags |= 0x400,
            0xFA => self.cpu.eflags &= !0x200,
            0xFB => self.cpu.eflags |= 0x200,
            0xF5 => self.cpu.eflags ^= 1,
            0x99 => { if op32 { self.cpu.edx = if (self.cpu.eax as i32) < 0 { 0xFFFF_FFFF } else { 0 }; } else { self.cpu.edx = (self.cpu.edx & 0xFFFF_0000) | (if (self.cpu.eax as i16) < 0 { 0xFFFF } else { 0 }); } } // CDQ/CWD
            0x98 => { if op32 { self.cpu.eax = (self.cpu.eax as i16 as i32) as u32; } else { self.cpu.eax = (self.cpu.eax & 0xFFFF_0000) | ((self.cpu.eax as i8 as i16 as u16) as u32); } } // CWDE/CBW
            0x60 => { // PUSHAD
                let sp = self.cpu.esp; if op32 { self.push32s(self.cpu.eax); self.push32s(self.cpu.ecx); self.push32s(self.cpu.edx); self.push32s(self.cpu.ebx); self.push32s(sp); self.push32s(self.cpu.ebp); self.push32s(self.cpu.esi); self.push32s(self.cpu.edi); }
                else { let s=self.cpu.esp as u16; self.push16(self.cpu.eax as u16); self.push16(self.cpu.ecx as u16); self.push16(self.cpu.edx as u16); self.push16(self.cpu.ebx as u16); self.push16(s); self.push16(self.cpu.ebp as u16); self.push16(self.cpu.esi as u16); self.push16(self.cpu.edi as u16); }
            }
            0x61 => { if op32 { self.cpu.edi=self.pop32s(); self.cpu.esi=self.pop32s(); self.cpu.ebp=self.pop32s(); let _=self.pop32s(); self.cpu.ebx=self.pop32s(); self.cpu.edx=self.pop32s(); self.cpu.ecx=self.pop32s(); self.cpu.eax=self.pop32s(); }
                else { self.cpu.edi=(self.cpu.edi&0xFFFF_0000)|(self.pop16() as u32); self.cpu.esi=(self.cpu.esi&0xFFFF_0000)|(self.pop16() as u32); self.cpu.ebp=(self.cpu.ebp&0xFFFF_0000)|(self.pop16() as u32); let _=self.pop16(); self.cpu.ebx=(self.cpu.ebx&0xFFFF_0000)|(self.pop16() as u32); self.cpu.edx=(self.cpu.edx&0xFFFF_0000)|(self.pop16() as u32); self.cpu.ecx=(self.cpu.ecx&0xFFFF_0000)|(self.pop16() as u32); self.cpu.eax=(self.cpu.eax&0xFFFF_0000)|(self.pop16() as u32); } }
            0x9C => { if op32 { self.push32s(self.cpu.eflags); } else { self.push16(self.cpu.eflags as u16); } } // PUSHF
            0x9D => { if op32 { self.cpu.eflags = self.pop32s() | 2; } else { let v=self.pop16(); self.cpu.eflags = (self.cpu.eflags & 0xFFFF_0000) | (v as u32) | 2; } } // POPF
            0x06 => self.push16(self.cpu.es.sel),
            0x0E => self.push16(self.cpu.cs.sel),
            0x16 => self.push16(self.cpu.ss.sel),
            0x1E => self.push16(self.cpu.ds.sel),
            0x07 => { let v=self.pop16(); self.cpu.set_sreg(ES, v, &self.mem); }
            0x17 => { let v=self.pop16(); self.cpu.set_sreg(SS, v, &self.mem); }
            0x1F => { let v=self.pop16(); self.cpu.set_sreg(DS, v, &self.mem); }
            0x0F => { self.exec_0f(op32, addr32, seg_ov); }

            // MOV r8, imm8
            0xB0..=0xB7 => { let r=op-0xB0; let v=self.fetch8(); self.cpu.set_reg8(r,v); }
            // MOV r16/32, imm
            0xB8..=0xBF => { let r=op-0xB8; if op32 { let v=self.fetch32(); self.cpu.set_reg32(r,v); } else { let v=self.fetch16(); self.cpu.set_reg16(r,v); } }

            // PUSH r16/32
            0x50..=0x57 => { let r=op-0x50; let v= if op32 { self.cpu.get_reg32(r) } else { self.cpu.get_reg16(r) as u32 }; self.push_val(v, op32); }
            // POP r16/32
            0x58..=0x5F => { let r=op-0x58; let v=self.pop_val(op32); if op32 { self.cpu.set_reg32(r,v); } else { self.cpu.set_reg16(r, v as u16); } }

            // XCHG AX,r
            0x91..=0x97 => { let r=op-0x90; if op32 { let t=self.cpu.eax; self.cpu.eax=self.cpu.get_reg32(r); self.cpu.set_reg32(r,t); } else { let t=self.cpu.eax as u16; self.cpu.set_reg16(0, self.cpu.get_reg16(r)); self.cpu.set_reg16(r,t); } }

            // short jmp/jcc
            0xEB => { let rel=self.fetch8() as i8 as i32; self.cpu.eip = if op32 { self.cpu.eip.wrapping_add(rel as u32) } else { (self.cpu.eip as u16).wrapping_add(rel as u16) as u32 }; }
            0xE9 => { if op32 { let rel=self.fetch32() as i32; self.cpu.eip = self.cpu.eip.wrapping_add(rel as u32); } else { let rel=self.fetch16() as i16; self.cpu.eip = (self.cpu.eip as u16).wrapping_add(rel as u16) as u32; } }
            0xE8 => { if op32 { let rel=self.fetch32() as i32; let ret=self.cpu.eip; self.push32s(ret); self.cpu.eip = self.cpu.eip.wrapping_add(rel as u32); } else { let rel=self.fetch16() as i16; let ret=self.cpu.eip as u16; self.push16(ret); self.cpu.eip = (self.cpu.eip as u16).wrapping_add(rel as u16) as u32; } }
            0xC3 => { if op32 { self.cpu.eip = self.pop32s(); } else { self.cpu.eip = self.pop16() as u32; } }
            0xC2 => { let imm=self.fetch16(); if op32 { self.cpu.eip=self.pop32s(); self.cpu.esp=self.cpu.esp.wrapping_add(imm as u32); } else { self.cpu.eip=self.pop16() as u32; self.cpu.esp=(self.cpu.esp&0xFFFF_0000)|((self.cpu.esp as u16).wrapping_add(imm) as u32); } }
            0xCB => { if op32 { self.cpu.eip=self.pop32s(); let cs=self.pop32s() as u16; self.cpu.set_sreg(CS, cs, &self.mem); } else { self.cpu.eip=self.pop16() as u32; let cs=self.pop16(); self.cpu.set_sreg(CS, cs, &self.mem); } } // RETF
            0xCA => { let imm=self.fetch16(); if op32 { self.cpu.eip=self.pop32s(); let cs=self.pop32s() as u16; self.cpu.set_sreg(CS, cs, &self.mem); self.cpu.esp=self.cpu.esp.wrapping_add(imm as u32); } else { self.cpu.eip=self.pop16() as u32; let cs=self.pop16(); self.cpu.set_sreg(CS, cs, &self.mem); self.cpu.esp=(self.cpu.esp&0xFFFF_0000)|((self.cpu.esp as u16).wrapping_add(imm) as u32); } }

            0x74 => jcc!(self.cpu.zf()),
            0x75 => jcc!(!self.cpu.zf()),
            0x7C => jcc!(self.cpu.sf() != self.cpu.of()),
            0x7D => jcc!(self.cpu.sf() == self.cpu.of()),
            0x7E => jcc!(self.cpu.zf() || (self.cpu.sf() != self.cpu.of())),
            0x7F => jcc!(!self.cpu.zf() && (self.cpu.sf() == self.cpu.of())),
            0x72 => jcc!(self.cpu.cf()),
            0x73 => jcc!(!self.cpu.cf()),
            0x76 => jcc!(self.cpu.cf() || self.cpu.zf()),
            0x77 => jcc!(!self.cpu.cf() && !self.cpu.zf()),
            0x70 => jcc!(self.cpu.of()),
            0x71 => jcc!(!self.cpu.of()),
            0x78 => jcc!(self.cpu.sf()),
            0x79 => jcc!(!self.cpu.sf()),
            0x7A => jcc!(self.cpu.pf()),
            0x7B => jcc!(!self.cpu.pf()),

            0xE0 => { let rel=self.fetch8() as i8 as i32; self.cpu.ecx = (self.cpu.ecx & 0xFFFF_0000) | ((self.cpu.ecx as u16).wrapping_sub(1) as u32); if (self.cpu.ecx as u16) != 0 && !self.cpu.zf() { self.cpu.eip = (self.cpu.eip as u16).wrapping_add(rel as u16) as u32; } }
            0xE1 => { let rel=self.fetch8() as i8 as i32; self.cpu.ecx = (self.cpu.ecx & 0xFFFF_0000) | ((self.cpu.ecx as u16).wrapping_sub(1) as u32); if (self.cpu.ecx as u16) != 0 && self.cpu.zf() { self.cpu.eip = (self.cpu.eip as u16).wrapping_add(rel as u16) as u32; } }
            0xE2 => { let rel=self.fetch8() as i8 as i32; if addr32 { self.cpu.ecx = self.cpu.ecx.wrapping_sub(1); if self.cpu.ecx != 0 { self.cpu.eip = self.cpu.eip.wrapping_add(rel as u32); } } else { let c=(self.cpu.ecx as u16).wrapping_sub(1); self.cpu.ecx = (self.cpu.ecx & 0xFFFF_0000) | (c as u32); if c != 0 { self.cpu.eip = (self.cpu.eip as u16).wrapping_add(rel as u16) as u32; } } }
            0xE3 => { let rel=self.fetch8() as i8 as i32; let c = if addr32 { self.cpu.ecx } else { self.cpu.ecx as u16 as u32 }; if c == 0 { self.cpu.eip = if op32 { self.cpu.eip.wrapping_add(rel as u32) } else { (self.cpu.eip as u16).wrapping_add(rel as u16) as u32 }; } }

            // INT / IRET
            0xCD => { let n=self.fetch8(); return Some(n); }
            0xCC => { return Some(3); }
            0xCF => { // IRET
                if op32 { let ip=self.pop32s(); let cs=self.pop32s() as u16; let fl=self.pop32s(); self.cpu.eip=ip; self.cpu.set_sreg(CS, cs, &self.mem); self.cpu.eflags=fl|2; }
                else { let ip=self.pop16() as u32; let cs=self.pop16(); let fl=self.pop16() as u32; self.cpu.eip=ip; self.cpu.set_sreg(CS, cs, &self.mem); self.cpu.eflags=(self.cpu.eflags&0xFFFF_0000)|fl|2; }
            }

            // LEA
            0x8D => { let m=self.fetch8(); let (modb,reg,rm)=modrm(m); let (_s,off)=self.ea(modb,rm,addr32,seg_ov); if op32 { self.cpu.set_reg32(reg, off); } else { self.cpu.set_reg16(reg, off as u16); } }
            // MOV r/m,r and r,r/m
            0x88 => { let m=self.fetch8(); let (modb,reg,rm)=modrm(m); let v=self.cpu.get_reg8(reg); self.rm8_set(modb,rm,addr32,seg_ov.unwrap_or(DS), v); }
            0x89 => { let m=self.fetch8(); let (modb,reg,rm)=modrm(m); if op32 { let v=self.cpu.get_reg32(reg); self.rm32_set(modb,rm,addr32,seg_ov.unwrap_or(DS), v); } else { let v=self.cpu.get_reg16(reg); self.rm16_set(modb,rm,addr32,seg_ov.unwrap_or(DS), v); } }
            0x8A => { let m=self.fetch8(); let (modb,reg,rm)=modrm(m); let v=self.rm8_get(modb,rm,addr32,seg_ov.unwrap_or(DS)); self.cpu.set_reg8(reg,v); }
            0x8B => { let m=self.fetch8(); let (modb,reg,rm)=modrm(m); if op32 { let v=self.rm32_get(modb,rm,addr32,seg_ov.unwrap_or(DS)); self.cpu.set_reg32(reg,v); } else { let v=self.rm16_get(modb,rm,addr32,seg_ov.unwrap_or(DS)); self.cpu.set_reg16(reg,v); } }
            0x8C => { let m=self.fetch8(); let (modb,reg,rm)=modrm(m); let sreg=(reg&3) as u8; let v=self.cpu.seg(sreg).sel; self.rm16_set(modb,rm,addr32,seg_ov.unwrap_or(DS), v); }
            0x8E => { let m=self.fetch8(); let (modb,reg,rm)=modrm(m); let sreg=(reg&3) as u8; let v=self.rm16_get(modb,rm,addr32,seg_ov.unwrap_or(DS)); self.cpu.set_sreg(sreg, v, &self.mem); }

            // ALU r/m,r
            0x00 => { let m=self.fetch8(); let (modb,reg,rm)=modrm(m); let a=self.rm8_get(modb,rm,addr32,seg); let b=self.cpu.get_reg8(reg); let v=self.add8(a,b,false); self.rm8_set(modb,rm,addr32,seg,v); }
            0x01 => { let m=self.fetch8(); let (modb,reg,rm)=modrm(m); if op32 { let a=self.rm32_get(modb,rm,addr32,seg); let b=self.cpu.get_reg32(reg); let v=self.add32(a,b,false); self.rm32_set(modb,rm,addr32,seg,v);} else { let a=self.rm16_get(modb,rm,addr32,seg); let b=self.cpu.get_reg16(reg); let v=self.add16(a,b,false); self.rm16_set(modb,rm,addr32,seg,v);} }
            0x02 => { let m=self.fetch8(); let (modb,reg,rm)=modrm(m); let b=self.rm8_get(modb,rm,addr32,seg); let a=self.cpu.get_reg8(reg); let v=self.add8(a,b,false); self.cpu.set_reg8(reg,v); }
            0x03 => { let m=self.fetch8(); let (modb,reg,rm)=modrm(m); if op32 { let b=self.rm32_get(modb,rm,addr32,seg); let a=self.cpu.get_reg32(reg); let v=self.add32(a,b,false); self.cpu.set_reg32(reg,v);} else { let b=self.rm16_get(modb,rm,addr32,seg); let a=self.cpu.get_reg16(reg); let v=self.add16(a,b,false); self.cpu.set_reg16(reg,v);} }
            0x08 => { let m=self.fetch8(); let (modb,reg,rm)=modrm(m); let a=self.rm8_get(modb,rm,addr32,seg); let b=self.cpu.get_reg8(reg); let v=a|b; self.set_logic8(v); self.rm8_set(modb,rm,addr32,seg,v); }
            0x09 => { let m=self.fetch8(); let (modb,reg,rm)=modrm(m); if op32 { let a=self.rm32_get(modb,rm,addr32,seg); let b=self.cpu.get_reg32(reg); let v=a|b; self.set_logic32(v); self.rm32_set(modb,rm,addr32,seg,v);} else { let a=self.rm16_get(modb,rm,addr32,seg); let b=self.cpu.get_reg16(reg); let v=a|b; self.set_logic16(v); self.rm16_set(modb,rm,addr32,seg,v);} }
            0x0A => { let m=self.fetch8(); let (modb,reg,rm)=modrm(m); let b=self.rm8_get(modb,rm,addr32,seg); let a=self.cpu.get_reg8(reg); let v=a|b; self.set_logic8(v); self.cpu.set_reg8(reg,v); }
            0x0B => { let m=self.fetch8(); let (modb,reg,rm)=modrm(m); if op32 { let b=self.rm32_get(modb,rm,addr32,seg); let a=self.cpu.get_reg32(reg); let v=a|b; self.set_logic32(v); self.cpu.set_reg32(reg,v);} else { let b=self.rm16_get(modb,rm,addr32,seg); let a=self.cpu.get_reg16(reg); let v=a|b; self.set_logic16(v); self.cpu.set_reg16(reg,v);} }
            // ADC
            0x10 => { let m=self.fetch8(); let (modb,reg,rm)=modrm(m); let a=self.rm8_get(modb,rm,addr32,seg); let b=self.cpu.get_reg8(reg); let v=self.add8(a,b,self.cpu.cf()); self.rm8_set(modb,rm,addr32,seg,v); }
            0x11 => { let m=self.fetch8(); let (modb,reg,rm)=modrm(m); if op32 { let a=self.rm32_get(modb,rm,addr32,seg); let b=self.cpu.get_reg32(reg); let v=self.add32(a,b,self.cpu.cf()); self.rm32_set(modb,rm,addr32,seg,v);} else { let a=self.rm16_get(modb,rm,addr32,seg); let b=self.cpu.get_reg16(reg); let v=self.add16(a,b,self.cpu.cf()); self.rm16_set(modb,rm,addr32,seg,v);} }
            0x12 => { let m=self.fetch8(); let (modb,reg,rm)=modrm(m); let b=self.rm8_get(modb,rm,addr32,seg); let a=self.cpu.get_reg8(reg); let v=self.add8(a,b,self.cpu.cf()); self.cpu.set_reg8(reg,v); }
            0x13 => { let m=self.fetch8(); let (modb,reg,rm)=modrm(m); if op32 { let b=self.rm32_get(modb,rm,addr32,seg); let a=self.cpu.get_reg32(reg); let v=self.add32(a,b,self.cpu.cf()); self.cpu.set_reg32(reg,v);} else { let b=self.rm16_get(modb,rm,addr32,seg); let a=self.cpu.get_reg16(reg); let v=self.add16(a,b,self.cpu.cf()); self.cpu.set_reg16(reg,v);} }
            0x14 => { let v=self.fetch8(); let a=self.cpu.eax as u8; let r=self.add8(a,v,self.cpu.cf()); self.cpu.eax=(self.cpu.eax&0xFFFF_FF00)|(r as u32); }
            0x15 => { if op32 { let v=self.fetch32(); let a=self.cpu.eax; let r=self.add32(a,v,self.cpu.cf()); self.cpu.eax=r; } else { let v=self.fetch16(); let a=self.cpu.eax as u16; let r=self.add16(a,v,self.cpu.cf()); self.cpu.eax=(self.cpu.eax&0xFFFF_0000)|(r as u32); } }
            // SBB
            0x18 => { let m=self.fetch8(); let (modb,reg,rm)=modrm(m); let a=self.rm8_get(modb,rm,addr32,seg); let b=self.cpu.get_reg8(reg); let v=self.sub8(a,b,self.cpu.cf()); self.rm8_set(modb,rm,addr32,seg,v); }
            0x19 => { let m=self.fetch8(); let (modb,reg,rm)=modrm(m); if op32 { let a=self.rm32_get(modb,rm,addr32,seg); let b=self.cpu.get_reg32(reg); let v=self.sub32(a,b,self.cpu.cf()); self.rm32_set(modb,rm,addr32,seg,v);} else { let a=self.rm16_get(modb,rm,addr32,seg); let b=self.cpu.get_reg16(reg); let v=self.sub16(a,b,self.cpu.cf()); self.rm16_set(modb,rm,addr32,seg,v);} }
            0x1A => { let m=self.fetch8(); let (modb,reg,rm)=modrm(m); let b=self.rm8_get(modb,rm,addr32,seg); let a=self.cpu.get_reg8(reg); let v=self.sub8(a,b,self.cpu.cf()); self.cpu.set_reg8(reg,v); }
            0x1B => { let m=self.fetch8(); let (modb,reg,rm)=modrm(m); if op32 { let b=self.rm32_get(modb,rm,addr32,seg); let a=self.cpu.get_reg32(reg); let v=self.sub32(a,b,self.cpu.cf()); self.cpu.set_reg32(reg,v);} else { let b=self.rm16_get(modb,rm,addr32,seg); let a=self.cpu.get_reg16(reg); let v=self.sub16(a,b,self.cpu.cf()); self.cpu.set_reg16(reg,v);} }
            0x1C => { let v=self.fetch8(); let a=self.cpu.eax as u8; let r=self.sub8(a,v,self.cpu.cf()); self.cpu.eax=(self.cpu.eax&0xFFFF_FF00)|(r as u32); }
            0x1D => { if op32 { let v=self.fetch32(); let a=self.cpu.eax; let r=self.sub32(a,v,self.cpu.cf()); self.cpu.eax=r; } else { let v=self.fetch16(); let a=self.cpu.eax as u16; let r=self.sub16(a,v,self.cpu.cf()); self.cpu.eax=(self.cpu.eax&0xFFFF_0000)|(r as u32); } }
            0x20 => { let m=self.fetch8(); let (modb,reg,rm)=modrm(m); let a=self.rm8_get(modb,rm,addr32,seg); let b=self.cpu.get_reg8(reg); let v=a&b; self.set_logic8(v); self.rm8_set(modb,rm,addr32,seg,v); }
            0x21 => { let m=self.fetch8(); let (modb,reg,rm)=modrm(m); if op32 { let a=self.rm32_get(modb,rm,addr32,seg); let b=self.cpu.get_reg32(reg); let v=a&b; self.set_logic32(v); self.rm32_set(modb,rm,addr32,seg,v);} else { let a=self.rm16_get(modb,rm,addr32,seg); let b=self.cpu.get_reg16(reg); let v=a&b; self.set_logic16(v); self.rm16_set(modb,rm,addr32,seg,v);} }
            0x22 => { let m=self.fetch8(); let (modb,reg,rm)=modrm(m); let b=self.rm8_get(modb,rm,addr32,seg); let a=self.cpu.get_reg8(reg); let v=a&b; self.set_logic8(v); self.cpu.set_reg8(reg,v); }
            0x23 => { let m=self.fetch8(); let (modb,reg,rm)=modrm(m); if op32 { let b=self.rm32_get(modb,rm,addr32,seg); let a=self.cpu.get_reg32(reg); let v=a&b; self.set_logic32(v); self.cpu.set_reg32(reg,v);} else { let b=self.rm16_get(modb,rm,addr32,seg); let a=self.cpu.get_reg16(reg); let v=a&b; self.set_logic16(v); self.cpu.set_reg16(reg,v);} }
            0x28 => { let m=self.fetch8(); let (modb,reg,rm)=modrm(m); let a=self.rm8_get(modb,rm,addr32,seg); let b=self.cpu.get_reg8(reg); let v=self.sub8(a,b,false); self.rm8_set(modb,rm,addr32,seg,v); }
            0x29 => { let m=self.fetch8(); let (modb,reg,rm)=modrm(m); if op32 { let a=self.rm32_get(modb,rm,addr32,seg); let b=self.cpu.get_reg32(reg); let v=self.sub32(a,b,false); self.rm32_set(modb,rm,addr32,seg,v);} else { let a=self.rm16_get(modb,rm,addr32,seg); let b=self.cpu.get_reg16(reg); let v=self.sub16(a,b,false); self.rm16_set(modb,rm,addr32,seg,v);} }
            0x2A => { let m=self.fetch8(); let (modb,reg,rm)=modrm(m); let b=self.rm8_get(modb,rm,addr32,seg); let a=self.cpu.get_reg8(reg); let v=self.sub8(a,b,false); self.cpu.set_reg8(reg,v); }
            0x2B => { let m=self.fetch8(); let (modb,reg,rm)=modrm(m); if op32 { let b=self.rm32_get(modb,rm,addr32,seg); let a=self.cpu.get_reg32(reg); let v=self.sub32(a,b,false); self.cpu.set_reg32(reg,v);} else { let b=self.rm16_get(modb,rm,addr32,seg); let a=self.cpu.get_reg16(reg); let v=self.sub16(a,b,false); self.cpu.set_reg16(reg,v);} }
            0x30 => { let m=self.fetch8(); let (modb,reg,rm)=modrm(m); let a=self.rm8_get(modb,rm,addr32,seg); let b=self.cpu.get_reg8(reg); let v=a^b; self.set_logic8(v); self.rm8_set(modb,rm,addr32,seg,v); }
            0x31 => { let m=self.fetch8(); let (modb,reg,rm)=modrm(m); if op32 { let a=self.rm32_get(modb,rm,addr32,seg); let b=self.cpu.get_reg32(reg); let v=a^b; self.set_logic32(v); self.rm32_set(modb,rm,addr32,seg,v);} else { let a=self.rm16_get(modb,rm,addr32,seg); let b=self.cpu.get_reg16(reg); let v=a^b; self.set_logic16(v); self.rm16_set(modb,rm,addr32,seg,v);} }
            0x32 => { let m=self.fetch8(); let (modb,reg,rm)=modrm(m); let b=self.rm8_get(modb,rm,addr32,seg); let a=self.cpu.get_reg8(reg); let v=a^b; self.set_logic8(v); self.cpu.set_reg8(reg,v); }
            0x33 => { let m=self.fetch8(); let (modb,reg,rm)=modrm(m); if op32 { let b=self.rm32_get(modb,rm,addr32,seg); let a=self.cpu.get_reg32(reg); let v=a^b; self.set_logic32(v); self.cpu.set_reg32(reg,v);} else { let b=self.rm16_get(modb,rm,addr32,seg); let a=self.cpu.get_reg16(reg); let v=a^b; self.set_logic16(v); self.cpu.set_reg16(reg,v);} }
            0x38 => { let m=self.fetch8(); let (modb,reg,rm)=modrm(m); let a=self.rm8_get(modb,rm,addr32,seg); let b=self.cpu.get_reg8(reg); let _=self.sub8(a,b,false); }
            0x39 => { let m=self.fetch8(); let (modb,reg,rm)=modrm(m); if op32 { let a=self.rm32_get(modb,rm,addr32,seg); let b=self.cpu.get_reg32(reg); let _=self.sub32(a,b,false);} else { let a=self.rm16_get(modb,rm,addr32,seg); let b=self.cpu.get_reg16(reg); let _=self.sub16(a,b,false);} }
            0x3A => { let m=self.fetch8(); let (modb,reg,rm)=modrm(m); let b=self.rm8_get(modb,rm,addr32,seg); let a=self.cpu.get_reg8(reg); let _=self.sub8(a,b,false); }
            0x3B => { let m=self.fetch8(); let (modb,reg,rm)=modrm(m); if op32 { let b=self.rm32_get(modb,rm,addr32,seg); let a=self.cpu.get_reg32(reg); let _=self.sub32(a,b,false);} else { let b=self.rm16_get(modb,rm,addr32,seg); let a=self.cpu.get_reg16(reg); let _=self.sub16(a,b,false);} }

            // ALU AL/AX/EAX, imm
            0x04 => { let v=self.fetch8(); let a=self.cpu.eax as u8; let r=self.add8(a,v,false); self.cpu.eax=(self.cpu.eax&0xFFFF_FF00)|(r as u32); }
            0x05 => { if op32 { let v=self.fetch32(); let a=self.cpu.eax; let r=self.add32(a,v,false); self.cpu.eax=r; } else { let v=self.fetch16(); let a=self.cpu.eax as u16; let r=self.add16(a,v,false); self.cpu.eax=(self.cpu.eax&0xFFFF_0000)|(r as u32); } }
            0x0C => { let v=self.fetch8(); let a=self.cpu.eax as u8; let r=a|v; self.set_logic8(r); self.cpu.eax=(self.cpu.eax&0xFFFF_FF00)|(r as u32); }
            0x0D => { if op32 { let v=self.fetch32(); let a=self.cpu.eax; let r=a|v; self.set_logic32(r); self.cpu.eax=r; } else { let v=self.fetch16(); let a=self.cpu.eax as u16; let r=a|v; self.set_logic16(r); self.cpu.eax=(self.cpu.eax&0xFFFF_0000)|(r as u32); } }
            0x24 => { let v=self.fetch8(); let a=self.cpu.eax as u8; let r=a&v; self.set_logic8(r); self.cpu.eax=(self.cpu.eax&0xFFFF_FF00)|(r as u32); }
            0x25 => { if op32 { let v=self.fetch32(); let a=self.cpu.eax; let r=a&v; self.set_logic32(r); self.cpu.eax=r; } else { let v=self.fetch16(); let a=self.cpu.eax as u16; let r=a&v; self.set_logic16(r); self.cpu.eax=(self.cpu.eax&0xFFFF_0000)|(r as u32); } }
            0x2C => { let v=self.fetch8(); let a=self.cpu.eax as u8; let _=self.sub8(a,v,false); }
            0x2D => { if op32 { let v=self.fetch32(); let a=self.cpu.eax; let _=self.sub32(a,v,false);} else { let v=self.fetch16(); let a=self.cpu.eax as u16; let _=self.sub16(a,v,false);} }
            0x34 => { let v=self.fetch8(); let a=self.cpu.eax as u8; let r=a^v; self.set_logic8(r); self.cpu.eax=(self.cpu.eax&0xFFFF_FF00)|(r as u32); }
            0x35 => { if op32 { let v=self.fetch32(); let a=self.cpu.eax; let r=a^v; self.set_logic32(r); self.cpu.eax=r; } else { let v=self.fetch16(); let a=self.cpu.eax as u16; let r=a^v; self.set_logic16(r); self.cpu.eax=(self.cpu.eax&0xFFFF_0000)|(r as u32); } }
            0x3C => { let v=self.fetch8(); let a=self.cpu.eax as u8; let _=self.sub8(a,v,false); }
            0x3D => { if op32 { let v=self.fetch32(); let a=self.cpu.eax; let _=self.sub32(a,v,false);} else { let v=self.fetch16(); let a=self.cpu.eax as u16; let _=self.sub16(a,v,false);} }

            // INC/DEC r16/32
            0x40..=0x47 => { let r=op-0x40; if op32 { let a=self.cpu.get_reg32(r); let v=self.add32(a,1,false); self.cpu.set_reg32(r,v);} else { let a=self.cpu.get_reg16(r); let v=self.add16(a,1,false); self.cpu.set_reg16(r,v);} }
            0x48..=0x4F => { let r=op-0x48; if op32 { let a=self.cpu.get_reg32(r); let v=self.sub32(a,1,false); self.cpu.set_reg32(r,v);} else { let a=self.cpu.get_reg16(r); let v=self.sub16(a,1,false); self.cpu.set_reg16(r,v);} }

            // PUSH imm
            0x68 => { if op32 { let v=self.fetch32(); self.push32s(v); } else { let v=self.fetch16() as u32; self.push16(v as u16); } }
            0x6A => { let v=self.fetch8() as i8 as i32 as u32; if op32 { self.push32s(v); } else { self.push16(v as u16); } }

            // IMUL r,r/m,imm
            0x69 => { let m=self.fetch8(); let (modb,reg,rm)=modrm(m); if op32 { let imm=self.fetch32() as i32; let src=self.rm32_get(modb,rm,addr32,seg_ov.unwrap_or(DS)) as i32; let r=(src as i64)*(imm as i64); self.cpu.set_reg32(reg, r as u32); let o = r < i32::MIN as i64 || r > i32::MAX as i64; self.cpu.set_cf(o); self.cpu.set_of(o); } else { let imm=self.fetch16() as i16 as i32; let src=self.rm16_get(modb,rm,addr32,seg_ov.unwrap_or(DS)) as i16 as i32; let r=src*imm; self.cpu.set_reg16(reg, r as u16); let o = r < i16::MIN as i32 || r > i16::MAX as i32; self.cpu.set_cf(o); self.cpu.set_of(o); } }
            0x6B => { let m=self.fetch8(); let (modb,reg,rm)=modrm(m); let imm=self.fetch8() as i8 as i32; if op32 { let src=self.rm32_get(modb,rm,addr32,seg_ov.unwrap_or(DS)) as i32; let r=(src as i64)*(imm as i64); self.cpu.set_reg32(reg, r as u32); let o=r<i32::MIN as i64||r>i32::MAX as i64; self.cpu.set_cf(o); self.cpu.set_of(o);} else { let src=self.rm16_get(modb,rm,addr32,seg_ov.unwrap_or(DS)) as i16 as i32; let r=src*imm; self.cpu.set_reg16(reg, r as u16); let o=r<i16::MIN as i32||r>i16::MAX as i32; self.cpu.set_cf(o); self.cpu.set_of(o);} }

            // TEST r/m,r
            0x84 => { let m=self.fetch8(); let (modb,reg,rm)=modrm(m); let a=self.rm8_get(modb,rm,addr32,seg); let b=self.cpu.get_reg8(reg); let v=a&b; self.set_logic8(v); }
            0x85 => { let m=self.fetch8(); let (modb,reg,rm)=modrm(m); if op32 { let a=self.rm32_get(modb,rm,addr32,seg); let b=self.cpu.get_reg32(reg); let v=a&b; self.set_logic32(v);} else { let a=self.rm16_get(modb,rm,addr32,seg); let b=self.cpu.get_reg16(reg); let v=a&b; self.set_logic16(v);} }
            0xA8 => { let v=self.fetch8(); let a=self.cpu.eax as u8; self.set_logic8(a&v); }
            0xA9 => { if op32 { let v=self.fetch32(); let a=self.cpu.eax; self.set_logic32(a&v); } else { let v=self.fetch16(); let a=self.cpu.eax as u16; self.set_logic16(a&v); } }

            // XCHG r/m,r
            0x86 => { let m=self.fetch8(); let (modb,reg,rm)=modrm(m); let a=self.rm8_get(modb,rm,addr32,seg); let b=self.cpu.get_reg8(reg); self.rm8_set(modb,rm,addr32,seg,b); self.cpu.set_reg8(reg,a); }
            0x87 => { let m=self.fetch8(); let (modb,reg,rm)=modrm(m); if op32 { let a=self.rm32_get(modb,rm,addr32,seg); let b=self.cpu.get_reg32(reg); self.rm32_set(modb,rm,addr32,seg,b); self.cpu.set_reg32(reg,a);} else { let a=self.rm16_get(modb,rm,addr32,seg); let b=self.cpu.get_reg16(reg); self.rm16_set(modb,rm,addr32,seg,b); self.cpu.set_reg16(reg,a);} }

            // MOV r/m, imm
            0xC6 => { let m=self.fetch8(); let (modb,_reg,rm)=modrm(m); let v=self.fetch8(); self.rm8_set(modb,rm,addr32,seg_ov.unwrap_or(DS), v); }
            0xC7 => { let m=self.fetch8(); let (modb,_reg,rm)=modrm(m); if op32 { let v=self.fetch32(); self.rm32_set(modb,rm,addr32,seg_ov.unwrap_or(DS), v); } else { let v=self.fetch16(); self.rm16_set(modb,rm,addr32,seg_ov.unwrap_or(DS), v); } }

            // MOV moffs
            0xA0 => { let off = if addr32 { self.fetch32() } else { self.fetch16() as u32 }; let v=self.rd8(seg_ov.unwrap_or(DS), off); self.cpu.eax=(self.cpu.eax&0xFFFF_FF00)|(v as u32); }
            0xA1 => { let off = if addr32 { self.fetch32() } else { self.fetch16() as u32 }; if op32 { self.cpu.eax=self.rd32(seg_ov.unwrap_or(DS), off);} else { self.cpu.eax=(self.cpu.eax&0xFFFF_0000)|(self.rd16(seg_ov.unwrap_or(DS), off) as u32);} }
            0xA2 => { let off = if addr32 { self.fetch32() } else { self.fetch16() as u32 }; self.wr8(seg_ov.unwrap_or(DS), off, self.cpu.eax as u8); }
            0xA3 => { let off = if addr32 { self.fetch32() } else { self.fetch16() as u32 }; if op32 { self.wr32(seg_ov.unwrap_or(DS), off, self.cpu.eax);} else { self.wr16(seg_ov.unwrap_or(DS), off, self.cpu.eax as u16);} }

            // String ops
            0xA4 => { let v=self.rd8(seg_ov.unwrap_or(DS), if addr32{self.cpu.esi}else{self.cpu.esi&0xFFFF}); self.wr8(ES, if addr32{self.cpu.edi}else{self.cpu.edi&0xFFFF}, v); let d=if self.cpu.df(){-1i32}else{1i32}; if addr32 { self.cpu.esi=self.cpu.esi.wrapping_add(d as u32); self.cpu.edi=self.cpu.edi.wrapping_add(d as u32);} else { self.cpu.esi=(self.cpu.esi&0xFFFF_0000)|((self.cpu.esi as u16).wrapping_add(d as u16) as u32); self.cpu.edi=(self.cpu.edi&0xFFFF_0000)|((self.cpu.edi as u16).wrapping_add(d as u16) as u32);} }
            0xA5 => { if op32 { let v=self.rd32(seg_ov.unwrap_or(DS), self.cpu.esi); self.wr32(ES,self.cpu.edi,v); let d=if self.cpu.df(){-4i32}else{4i32}; self.cpu.esi=self.cpu.esi.wrapping_add(d as u32); self.cpu.edi=self.cpu.edi.wrapping_add(d as u32);} else { let v=self.rd16(seg_ov.unwrap_or(DS), self.cpu.esi&0xFFFF); self.wr16(ES,self.cpu.edi&0xFFFF,v); let d=if self.cpu.df(){-2i32}else{2i32}; self.cpu.esi=(self.cpu.esi&0xFFFF_0000)|((self.cpu.esi as u16).wrapping_add(d as u16) as u32); self.cpu.edi=(self.cpu.edi&0xFFFF_0000)|((self.cpu.edi as u16).wrapping_add(d as u16) as u32);} }
            0xA6 => { let a=self.rd8(seg_ov.unwrap_or(DS), if addr32{self.cpu.esi}else{self.cpu.esi&0xFFFF}); let b=self.rd8(ES, if addr32{self.cpu.edi}else{self.cpu.edi&0xFFFF}); let _=self.sub8(a,b,false); let d=if self.cpu.df(){-1i32}else{1i32}; if addr32 { self.cpu.esi=self.cpu.esi.wrapping_add(d as u32); self.cpu.edi=self.cpu.edi.wrapping_add(d as u32);} else { self.cpu.esi=(self.cpu.esi&0xFFFF_0000)|((self.cpu.esi as u16).wrapping_add(d as u16) as u32); self.cpu.edi=(self.cpu.edi&0xFFFF_0000)|((self.cpu.edi as u16).wrapping_add(d as u16) as u32);} }
            0xA7 => { if op32 { let a=self.rd32(seg_ov.unwrap_or(DS), self.cpu.esi); let b=self.rd32(ES,self.cpu.edi); let _=self.sub32(a,b,false); let d=if self.cpu.df(){-4i32}else{4i32}; self.cpu.esi=self.cpu.esi.wrapping_add(d as u32); self.cpu.edi=self.cpu.edi.wrapping_add(d as u32);} else { let a=self.rd16(seg_ov.unwrap_or(DS), self.cpu.esi&0xFFFF); let b=self.rd16(ES,self.cpu.edi&0xFFFF); let _=self.sub16(a,b,false); let d=if self.cpu.df(){-2i32}else{2i32}; self.cpu.esi=(self.cpu.esi&0xFFFF_0000)|((self.cpu.esi as u16).wrapping_add(d as u16) as u32); self.cpu.edi=(self.cpu.edi&0xFFFF_0000)|((self.cpu.edi as u16).wrapping_add(d as u16) as u32);} }
            0xAA => { self.wr8(ES, if addr32{self.cpu.edi}else{self.cpu.edi&0xFFFF}, self.cpu.eax as u8); let d=if self.cpu.df(){-1i32}else{1i32}; if addr32 { self.cpu.edi=self.cpu.edi.wrapping_add(d as u32);} else { self.cpu.edi=(self.cpu.edi&0xFFFF_0000)|((self.cpu.edi as u16).wrapping_add(d as u16) as u32);} }
            0xAB => { if op32 { self.wr32(ES, self.cpu.edi, self.cpu.eax); let d=if self.cpu.df(){-4i32}else{4i32}; self.cpu.edi=self.cpu.edi.wrapping_add(d as u32);} else { self.wr16(ES, self.cpu.edi & 0xFFFF, self.cpu.eax as u16); let d=if self.cpu.df(){-2i32}else{2i32}; self.cpu.edi=(self.cpu.edi&0xFFFF_0000)|((self.cpu.edi as u16).wrapping_add(d as u16) as u32);} }
            0xAC => { let v=self.rd8(seg_ov.unwrap_or(DS), if addr32{self.cpu.esi}else{self.cpu.esi&0xFFFF}); self.cpu.eax=(self.cpu.eax&0xFFFF_FF00)|(v as u32); let d=if self.cpu.df(){-1i32}else{1i32}; if addr32 { self.cpu.esi=self.cpu.esi.wrapping_add(d as u32);} else { self.cpu.esi=(self.cpu.esi&0xFFFF_0000)|((self.cpu.esi as u16).wrapping_add(d as u16) as u32);} }
            0xAD => { if op32 { let v=self.rd32(seg_ov.unwrap_or(DS), self.cpu.esi); self.cpu.eax=v; let d=if self.cpu.df(){-4i32}else{4i32}; self.cpu.esi=self.cpu.esi.wrapping_add(d as u32);} else { let v=self.rd16(seg_ov.unwrap_or(DS), self.cpu.esi & 0xFFFF); self.cpu.eax=(self.cpu.eax&0xFFFF_0000)|(v as u32); let d=if self.cpu.df(){-2i32}else{2i32}; self.cpu.esi=(self.cpu.esi&0xFFFF_0000)|((self.cpu.esi as u16).wrapping_add(d as u16) as u32);} }
            0xAE => { let a=self.cpu.eax as u8; let b=self.rd8(ES, if addr32{self.cpu.edi}else{self.cpu.edi&0xFFFF}); let _=self.sub8(a,b,false); let d=if self.cpu.df(){-1i32}else{1i32}; if addr32 { self.cpu.edi=self.cpu.edi.wrapping_add(d as u32);} else { self.cpu.edi=(self.cpu.edi&0xFFFF_0000)|((self.cpu.edi as u16).wrapping_add(d as u16) as u32);} }
            0xAF => { if op32 { let a=self.cpu.eax; let b=self.rd32(ES,self.cpu.edi); let _=self.sub32(a,b,false); let d=if self.cpu.df(){-4i32}else{4i32}; self.cpu.edi=self.cpu.edi.wrapping_add(d as u32);} else { let a=self.cpu.eax as u16; let b=self.rd16(ES,self.cpu.edi&0xFFFF); let _=self.sub16(a,b,false); let d=if self.cpu.df(){-2i32}else{2i32}; self.cpu.edi=(self.cpu.edi&0xFFFF_0000)|((self.cpu.edi as u16).wrapping_add(d as u16) as u32);} }

            // Group 80/81/83/C0/C1/D0/D1/D2/D3 / F6/F7 / FF
            0x80 | 0x82 => { let m=self.fetch8(); let (modb,op2,rm)=modrm(m); let imm=self.fetch8(); let a=self.rm8_get(modb,rm,addr32,seg); let r=self.alu8(op2,a,imm); if op2!=7 { self.rm8_set(modb,rm,addr32,seg,r); } }
            0x81 => { let m=self.fetch8(); let (modb,op2,rm)=modrm(m); if op32 { let imm=self.fetch32(); let a=self.rm32_get(modb,rm,addr32,seg); let r=self.alu32(op2,a,imm); if op2!=7 { self.rm32_set(modb,rm,addr32,seg,r);} } else { let imm=self.fetch16(); let a=self.rm16_get(modb,rm,addr32,seg); let r=self.alu16(op2,a,imm); if op2!=7 { self.rm16_set(modb,rm,addr32,seg,r);} } }
            0x83 => { let m=self.fetch8(); let (modb,op2,rm)=modrm(m); if op32 { let imm=self.fetch8() as i8 as i32 as u32; let a=self.rm32_get(modb,rm,addr32,seg); let r=self.alu32(op2,a,imm); if op2!=7 { self.rm32_set(modb,rm,addr32,seg,r);} } else { let imm=self.fetch8() as i8 as i16 as u16; let a=self.rm16_get(modb,rm,addr32,seg); let r=self.alu16(op2,a,imm); if op2!=7 { self.rm16_set(modb,rm,addr32,seg,r);} } }
            0xC0 => { let m=self.fetch8(); let (modb,op2,rm)=modrm(m); let cnt=self.fetch8() & 31; let a=self.rm8_get(modb,rm,addr32,seg); let r=self.shift8(op2,a,cnt); self.rm8_set(modb,rm,addr32,seg,r); }
            0xC1 => { let m=self.fetch8(); let (modb,op2,rm)=modrm(m); let cnt=self.fetch8() & 31; if op32 { let a=self.rm32_get(modb,rm,addr32,seg); let r=self.shift32(op2,a,cnt); self.rm32_set(modb,rm,addr32,seg,r);} else { let a=self.rm16_get(modb,rm,addr32,seg); let r=self.shift16(op2,a,cnt as u8); self.rm16_set(modb,rm,addr32,seg,r);} }
            0xD0 => { let m=self.fetch8(); let (modb,op2,rm)=modrm(m); let a=self.rm8_get(modb,rm,addr32,seg); let r=self.shift8(op2,a,1); self.rm8_set(modb,rm,addr32,seg,r); }
            0xD1 => { let m=self.fetch8(); let (modb,op2,rm)=modrm(m); if op32 { let a=self.rm32_get(modb,rm,addr32,seg); let r=self.shift32(op2,a,1); self.rm32_set(modb,rm,addr32,seg,r);} else { let a=self.rm16_get(modb,rm,addr32,seg); let r=self.shift16(op2,a,1); self.rm16_set(modb,rm,addr32,seg,r);} }
            0xD2 => { let m=self.fetch8(); let (modb,op2,rm)=modrm(m); let cnt=self.cpu.ecx as u8 & 31; let a=self.rm8_get(modb,rm,addr32,seg); let r=self.shift8(op2,a,cnt); self.rm8_set(modb,rm,addr32,seg,r); }
            0xD3 => { let m=self.fetch8(); let (modb,op2,rm)=modrm(m); let cnt=self.cpu.ecx as u8 & 31; if op32 { let a=self.rm32_get(modb,rm,addr32,seg); let r=self.shift32(op2,a,cnt); self.rm32_set(modb,rm,addr32,seg,r);} else { let a=self.rm16_get(modb,rm,addr32,seg); let r=self.shift16(op2,a,cnt); self.rm16_set(modb,rm,addr32,seg,r);} }

            0xF6 => { let m=self.fetch8(); let (modb,op2,rm)=modrm(m); let a=self.rm8_get(modb,rm,addr32,seg); self.grp_f6(op2,a); if op2==2 || op2==3 { self.rm8_set(modb,rm,addr32,seg, (0u8).wrapping_sub(a) /*only for NEG*/); } }
            0xF7 => { let m=self.fetch8(); let (modb,op2,rm)=modrm(m); if op32 { let a=self.rm32_get(modb,rm,addr32,seg); self.grp_f7_32(op2,a, modb,rm,addr32,seg_ov.unwrap_or(DS)); } else { let a=self.rm16_get(modb,rm,addr32,seg); self.grp_f7_16(op2,a, modb,rm,addr32,seg_ov.unwrap_or(DS)); } }

            0xFE => { let m=self.fetch8(); let (modb,op2,rm)=modrm(m); let a=self.rm8_get(modb,rm,addr32,seg); let r= if op2==0 { self.add8(a,1,false) } else { self.sub8(a,1,false) }; self.rm8_set(modb,rm,addr32,seg,r); }
            0xFF => { let m=self.fetch8(); let (modb,op2,rm)=modrm(m); if op32 { let a=self.rm32_get(modb,rm,addr32,seg); match op2 { 0=>{ let r=self.add32(a,1,false); self.rm32_set(modb,rm,addr32,seg,r);} 1=>{ let r=self.sub32(a,1,false); self.rm32_set(modb,rm,addr32,seg,r);} 2=>{ let ret=self.cpu.eip; self.push32s(ret); self.cpu.eip=a; } 4=>{ self.cpu.eip=a; } 6=>{ self.push32s(a); } _=>{ self.unknown(op, 0xFF, Some((modb,op2,rm))); } } } else { let a=self.rm16_get(modb,rm,addr32,seg); match op2 { 0=>{ let r=self.add16(a,1,false); self.rm16_set(modb,rm,addr32,seg,r);} 1=>{ let r=self.sub16(a,1,false); self.rm16_set(modb,rm,addr32,seg,r);} 2=>{ let ret=self.cpu.eip as u16; self.push16(ret); self.cpu.eip=a as u32; } 4=>{ self.cpu.eip=a as u32; } 6=>{ self.push16(a); } _=>{ self.unknown(op, 0xFF, Some((modb,op2,rm))); } } } }

            0xC9 => { // LEAVE
                if op32 { self.cpu.esp = self.cpu.ebp; self.cpu.ebp = self.pop32s(); } else { self.cpu.esp = (self.cpu.esp & 0xFFFF_0000) | (self.cpu.ebp as u16 as u32); let v=self.pop16(); self.cpu.ebp=(self.cpu.ebp&0xFFFF_0000)|(v as u32); }
            }
            0xC8 => { // ENTER imm16, imm8
                let size=self.fetch16(); let nest=self.fetch8() & 31; self.push_val(if op32{self.cpu.ebp}else{self.cpu.ebp as u16 as u32}, op32); let frame = self.cpu.esp; if nest>0 { /* simplified */ }
                self.cpu.ebp = frame; self.cpu.esp = self.cpu.esp.wrapping_sub(size as u32);
            }

            0xF4 => { self.cpu.halted = true; }

            _ => { self.unknown(op, op, None); }
        }
        self.steps += 1;
        None
    }

    fn unknown(&mut self, op:u8, ctx:u8, modrm_info: Option<(u8,u8,u8)>) {
        static mut N: u32 = 0;
        unsafe {
            if N < 80 {
                let mut sp = SerialPort::com1();
                if let Some((m,op2,rm)) = modrm_info {
                    let _ = writeln!(sp, "[cpu386] OP {:02X}/{:02X} modrm={:02X} (mod={} reg={} rm={}) EIP={:08X} CS={:04X} PE={}", op, ctx, (m<<6)|(op2<<3)|rm, m, op2, rm, self.cpu.eip, self.cpu.cs.sel, self.cpu.pe() as u8);
                } else {
                    let _ = writeln!(sp, "[cpu386] OP {:02X} no soportado EIP={:08X} CS={:04X} PE={}", op, self.cpu.eip.wrapping_sub(1), self.cpu.cs.sel, self.cpu.pe() as u8);
                }
                N += 1;
            }
        }
        self.cpu.fault = true;
        self.cpu.halted = true;
    }

    fn alu8(&mut self, op2:u8,a:u8,b:u8)->u8{ match op2 { 0=>self.add8(a,b,false),1=>{let v=a|b; self.set_logic8(v); v},2=>self.add8(a,b,self.cpu.cf()),3=>self.sub8(a,b,self.cpu.cf()),4=>{let v=a&b; self.set_logic8(v); v},5=>self.sub8(a,b,false),6=>{let v=a^b; self.set_logic8(v); v},7=>{self.sub8(a,b,false); a}, _=>a } }
    fn alu16(&mut self, op2:u8,a:u16,b:u16)->u16{ match op2 { 0=>self.add16(a,b,false),1=>{let v=a|b; self.set_logic16(v); v},2=>self.add16(a,b,self.cpu.cf()),3=>self.sub16(a,b,self.cpu.cf()),4=>{let v=a&b; self.set_logic16(v); v},5=>self.sub16(a,b,false),6=>{let v=a^b; self.set_logic16(v); v},7=>{self.sub16(a,b,false); a}, _=>a } }
    fn alu32(&mut self, op2:u8,a:u32,b:u32)->u32{ match op2 { 0=>self.add32(a,b,false),1=>{let v=a|b; self.set_logic32(v); v},2=>self.add32(a,b,self.cpu.cf()),3=>self.sub32(a,b,self.cpu.cf()),4=>{let v=a&b; self.set_logic32(v); v},5=>self.sub32(a,b,false),6=>{let v=a^b; self.set_logic32(v); v},7=>{self.sub32(a,b,false); a}, _=>a } }

    fn shift8(&mut self, op2:u8, a:u8, cnt:u8)->u8 { if cnt==0 { return a; } match op2 { 4|6=>{ let r=a<<cnt; if cnt>0 { self.cpu.set_cf((a>>(8-cnt.min(8)))&1!=0);} self.set_logic8(r); r } 5=>{ let r=a>>cnt; if cnt>0 { self.cpu.set_cf((a>>(cnt-1))&1!=0);} self.set_logic8(r); r } 7=>{ let r=((a as i8) >> cnt) as u8; if cnt>0 { self.cpu.set_cf((a>>(cnt-1))&1!=0);} self.set_logic8(r); r } 0=>{ let r=a<<cnt; if cnt>0 { self.cpu.set_cf((a>>(8-cnt.min(8)))&1!=0);} self.set_logic8(r); r } 1=>{ let r=a>>cnt; if cnt>0 { self.cpu.set_cf((a>>(cnt-1))&1!=0);} self.set_logic8(r); r } _=>a } }
    fn shift16(&mut self, op2:u8, a:u16, cnt:u8)->u16 { if cnt==0 { return a; } match op2 { 4|6|0=>{ let r=a<<cnt; self.cpu.set_cf((a>>(16-cnt.min(16)))&1!=0); self.set_logic16(r); r } 5|1=>{ let r=a>>cnt; self.cpu.set_cf((a>>(cnt-1))&1!=0); self.set_logic16(r); r } 7=>{ let r=((a as i16) >> cnt) as u16; self.cpu.set_cf((a>>(cnt-1))&1!=0); self.set_logic16(r); r } _=>a } }
    fn shift32(&mut self, op2:u8, a:u32, cnt:u8)->u32 { if cnt==0 { return a; } match op2 { 4|6|0=>{ let r=a<<cnt; self.cpu.set_cf((a>>(32-cnt.min(32)))&1!=0); self.set_logic32(r); r } 5|1=>{ let r=a>>cnt; self.cpu.set_cf((a>>(cnt-1))&1!=0); self.set_logic32(r); r } 7=>{ let r=((a as i32) >> cnt) as u32; self.cpu.set_cf((a>>(cnt-1))&1!=0); self.set_logic32(r); r } _=>a } }

    fn grp_f6(&mut self, op2:u8, a:u8) {
        match op2 {
            0|1 => { let imm=self.fetch8(); let _=self.sub8(a, imm, false); }
            2 => { /* NOT */ }
            3 => { /* NEG handled poorly; simplified */ let r=0u8.wrapping_sub(a); self.cpu.set_cf(a!=0); self.set_logic8(r); }
            4 => { let r=(self.cpu.eax as u8 as u16).wrapping_mul(a as u16); self.cpu.eax=(self.cpu.eax&0xFFFF_0000)|(r as u32); self.cpu.set_cf((r>>8)!=0); self.cpu.set_of((r>>8)!=0); }
            _ => {}
        }
    }
    fn grp_f7_16(&mut self, op2:u8, a:u16, modb:u8, rm:u8, addr32:bool, seg:u8) {
        match op2 {
            0|1 => { let imm=self.fetch16(); let _=self.sub16(a, imm, false); }
            2 => { let r=!a; self.rm16_set(modb,rm,addr32,seg,r); }
            3 => { let r=0u16.wrapping_sub(a); self.cpu.set_cf(a!=0); self.set_logic16(r); self.rm16_set(modb,rm,addr32,seg,r); }
            4 => { let r=(self.cpu.eax as u16 as u32) * (a as u32); self.cpu.eax=(self.cpu.eax&0xFFFF_0000)|((r as u16) as u32); self.cpu.edx=(self.cpu.edx&0xFFFF_0000)|(((r>>16) as u16) as u32); self.cpu.set_cf((r>>16)!=0); self.cpu.set_of((r>>16)!=0); }
            6 => { if a==0 { self.cpu.fault=true; self.cpu.halted=true; return; } let num=self.cpu.eax as u16; self.cpu.eax=(self.cpu.eax&0xFFFF_0000)|((num / a) as u32); self.cpu.edx=(self.cpu.edx&0xFFFF_0000)|((num % a) as u32); }
            7 => { if a==0 { self.cpu.fault=true; self.cpu.halted=true; return; } let num=((self.cpu.edx as u16 as u32) << 16) | (self.cpu.eax as u16 as u32); let num=num as i32; let d=a as i16 as i32; let q=(num/d) as i16 as u16; let rem=(num%d) as i16 as u16; self.cpu.eax=(self.cpu.eax&0xFFFF_0000)|(q as u32); self.cpu.edx=(self.cpu.edx&0xFFFF_0000)|(rem as u32); }
            _ => {}
        }
    }
    fn grp_f7_32(&mut self, op2:u8, a:u32, modb:u8, rm:u8, addr32:bool, seg:u8) {
        match op2 {
            0|1 => { let imm=self.fetch32(); let _=self.sub32(a, imm, false); }
            2 => { let r=!a; self.rm32_set(modb,rm,addr32,seg,r); }
            3 => { let r=0u32.wrapping_sub(a); self.cpu.set_cf(a!=0); self.set_logic32(r); self.rm32_set(modb,rm,addr32,seg,r); }
            4 => { let r=(self.cpu.eax as u64) * (a as u64); self.cpu.eax=r as u32; self.cpu.edx=(r>>32) as u32; self.cpu.set_cf(self.cpu.edx!=0); self.cpu.set_of(self.cpu.edx!=0); }
            6 => { if a==0 { self.cpu.fault=true; self.cpu.halted=true; return; } let num=self.cpu.eax as u32; self.cpu.eax=num / a; self.cpu.edx=num % a; }
            7 => { if a==0 { self.cpu.fault=true; self.cpu.halted=true; return; } let num=((self.cpu.edx as u64) << 32) | (self.cpu.eax as u64); let q=((num as i64) / (a as i32 as i64)) as i32 as u32; let rem=((num as i64) % (a as i32 as i64)) as i32 as u32; self.cpu.eax=q; self.cpu.edx=rem; }
            _ => {}
        }
    }

    fn exec_0f(&mut self, op32:bool, addr32:bool, seg_ov:Option<u8>) {
        let op2 = self.fetch8();
        match op2 {
            // Jcc rel16/32
            0x80..=0x8F => {
                let cond = self.cond(op2 & 0xF);
                let rel = if op32 { self.fetch32() as i32 } else { self.fetch16() as i16 as i32 };
                if cond { self.cpu.eip = self.cpu.eip.wrapping_add(rel as u32); }
            }
            // SETcc
            0x90..=0x9F => {
                let cond = self.cond(op2 & 0xF);
                let m=self.fetch8(); let (modb,_reg,rm)=modrm(m); self.rm8_set(modb,rm,addr32,seg_ov.unwrap_or(DS), if cond {1} else {0});
            }
            // MOVZX
            0xB6 => { let m=self.fetch8(); let (modb,reg,rm)=modrm(m); let v=self.rm8_get(modb,rm,addr32,seg_ov.unwrap_or(DS)) as u32; if op32 { self.cpu.set_reg32(reg,v); } else { self.cpu.set_reg16(reg,v as u16); } }
            0xB7 => { let m=self.fetch8(); let (modb,reg,rm)=modrm(m); let v=self.rm16_get(modb,rm,addr32,seg_ov.unwrap_or(DS)) as u32; self.cpu.set_reg32(reg,v); }
            // MOVSX
            0xBE => { let m=self.fetch8(); let (modb,reg,rm)=modrm(m); let v=self.rm8_get(modb,rm,addr32,seg_ov.unwrap_or(DS)) as i8 as i32 as u32; if op32 { self.cpu.set_reg32(reg,v); } else { self.cpu.set_reg16(reg,v as u16); } }
            0xBF => { let m=self.fetch8(); let (modb,reg,rm)=modrm(m); let v=self.rm16_get(modb,rm,addr32,seg_ov.unwrap_or(DS)) as i16 as i32 as u32; self.cpu.set_reg32(reg,v); }
            // IMUL r, r/m
            0xAF => { let m=self.fetch8(); let (modb,reg,rm)=modrm(m); if op32 { let a=self.cpu.get_reg32(reg) as i32; let b=self.rm32_get(modb,rm,addr32,seg_ov.unwrap_or(DS)) as i32; let r=(a as i64)*(b as i64); self.cpu.set_reg32(reg, r as u32); let o=r<i32::MIN as i64||r>i32::MAX as i64; self.cpu.set_cf(o); self.cpu.set_of(o);} else { let a=self.cpu.get_reg16(reg) as i16 as i32; let b=self.rm16_get(modb,rm,addr32,seg_ov.unwrap_or(DS)) as i16 as i32; let r=a*b; self.cpu.set_reg16(reg, r as u16); let o=r<i16::MIN as i32||r>i16::MAX as i32; self.cpu.set_cf(o); self.cpu.set_of(o);} }
            // PUSH/POP FS/GS
            0xA0 => { self.push16(self.cpu.fs.sel); }
            0xA1 => { let v=self.pop16(); self.cpu.set_sreg(FS, v, &self.mem); }
            0xA8 => { self.push16(self.cpu.gs.sel); }
            0xA9 => { let v=self.pop16(); self.cpu.set_sreg(GS, v, &self.mem); }
            // LAR/LSL (minimal)
            0x02 => { let m=self.fetch8(); let (modb,reg,rm)=modrm(m); let sel=self.rm16_get(modb,rm,addr32,seg_ov.unwrap_or(DS)); if let Some(d)=self.mem.read_descriptor(&self.cpu, sel){ let ar=((d.access as u32) << 8); self.cpu.set_reg32(reg, ar); self.cpu.set_zf(true);} else { self.cpu.set_zf(false);} }
            // LGDT/LIDT/LMSW/SGDT/SIDT/SMSW (0F 01 /x)
            0x01 => {
                let m=self.fetch8(); let (modb,reg,rm)=modrm(m);
                match reg {
                    2 => { // LGDT
                        let (s,o)= if modb==3 { (DS,0) } else { self.ea(modb,rm,addr32,seg_ov) };
                        let limit=self.rd16(s,o); let base= if op32 { self.rd32(s,o+2) } else { self.rd32(s,o+2) & 0x00FF_FFFF };
                        self.cpu.gdtr_limit = limit; self.cpu.gdtr_base = base;
                    }
                    3 => { // LIDT
                        let (s,o)= if modb==3 { (DS,0) } else { self.ea(modb,rm,addr32,seg_ov) };
                        let limit=self.rd16(s,o); let base= if op32 { self.rd32(s,o+2) } else { self.rd32(s,o+2) & 0x00FF_FFFF };
                        self.cpu.idtr_limit = limit; self.cpu.idtr_base = base;
                    }
                    0 => { /* SGDT */ let (s,o)= if modb==3 { (DS,0) } else { self.ea(modb,rm,addr32,seg_ov) }; self.wr16(s,o,self.cpu.gdtr_limit); self.wr32(s,o+2,self.cpu.gdtr_base); }
                    1 => { /* SIDT */ let (s,o)= if modb==3 { (DS,0) } else { self.ea(modb,rm,addr32,seg_ov) }; self.wr16(s,o,self.cpu.idtr_limit); self.wr32(s,o+2,self.cpu.idtr_base); }
                    4 => { /* SMSW */ if modb==3 { self.cpu.set_reg16(rm, self.cpu.cr0 as u16); } else { let (s,o)=self.ea(modb,rm,addr32,seg_ov); self.wr16(s,o,self.cpu.cr0 as u16);} }
                    6 => { /* LMSW */ let v= if modb==3 { self.cpu.get_reg16(rm) } else { let (s,o)=self.ea(modb,rm,addr32,seg_ov); self.rd16(s,o) }; self.cpu.cr0 = (self.cpu.cr0 & 0xFFFF_FFF0) | ((v as u32) & 0xF); }
                    _ => { self.unknown(0x0F, op2, Some((modb,reg,rm))); }
                }
            }
            // MOV CRx
            0x20 => { let m=self.fetch8(); let (modb,reg,rm)=modrm(m); let v = match reg { 0=>self.cpu.cr0,2=>self.cpu.cr2,3=>self.cpu.cr3,_=>0 }; if modb==3 { self.cpu.set_reg32(rm,v); } }
            0x22 => { let m=self.fetch8(); let (modb,reg,rm)=modrm(m); let v = if modb==3 { self.cpu.get_reg32(rm) } else { 0 }; match reg { 0=>{ self.cpu.cr0=v; }, 2=>self.cpu.cr2=v, 3=>self.cpu.cr3=v, _=>{} } }

            _ => { self.unknown(0x0F, op2, None); }
        }
    }

    fn cond(&self, cc:u8)->bool {
        match cc {
            0x0 => self.cpu.of(), 0x1 => !self.cpu.of(),
            0x2 => self.cpu.cf(), 0x3 => !self.cpu.cf(),
            0x4 => self.cpu.zf(), 0x5 => !self.cpu.zf(),
            0x6 => self.cpu.cf() || self.cpu.zf(), 0x7 => !self.cpu.cf() && !self.cpu.zf(),
            0x8 => self.cpu.sf(), 0x9 => !self.cpu.sf(),
            0xA => self.cpu.pf(), 0xB => !self.cpu.pf(),
            0xC => self.cpu.sf()!=self.cpu.of(), 0xD => self.cpu.sf()==self.cpu.of(),
            0xE => self.cpu.zf() || (self.cpu.sf()!=self.cpu.of()), 0xF => !self.cpu.zf() && (self.cpu.sf()==self.cpu.of()),
            _ => false
        }
    }
}
