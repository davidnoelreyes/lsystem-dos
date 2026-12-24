//! Memoria lineal 16MB + GDT/LDT para modo protegido (no_std).

use alloc::vec;
use alloc::vec::Vec;
use super::regs::{Cpu386, SegDesc};

pub const MEM_SIZE: usize = 8 * 1024 * 1024;

pub struct LinearMem {
    pub data: Vec<u8>,
}

impl LinearMem {
    pub fn new() -> Self {
        // intentar 8MB, luego 4MB
        let mut data = alloc::vec::Vec::new();
        if data.try_reserve_exact(8 * 1024 * 1024).is_ok() {
            data.resize(8 * 1024 * 1024, 0u8);
        } else if data.try_reserve_exact(4 * 1024 * 1024).is_ok() {
            data.resize(4 * 1024 * 1024, 0u8);
        } else {
            data.resize(2 * 1024 * 1024, 0u8);
        }
        Self { data }
    }

    #[inline] pub fn read_u8(&self, addr: u32) -> u8 {
        let mask = self.data.len().saturating_sub(1);
        let a = (addr as usize) & mask;
        if a < self.data.len() { self.data[a] } else { 0 }
    }
    #[inline] pub fn write_u8(&mut self, addr: u32, v: u8) {
        let mask = self.data.len().saturating_sub(1);
        let a = (addr as usize) & mask;
        if a < self.data.len() { self.data[a] = v; }
    }
    #[inline] pub fn read_u16(&self, addr: u32) -> u16 {
        (self.read_u8(addr) as u16) | ((self.read_u8(addr.wrapping_add(1)) as u16) << 8)
    }
    #[inline] pub fn write_u16(&mut self, addr: u32, v: u16) {
        self.write_u8(addr, v as u8);
        self.write_u8(addr.wrapping_add(1), (v >> 8) as u8);
    }
    #[inline] pub fn read_u32(&self, addr: u32) -> u32 {
        (self.read_u16(addr) as u32) | ((self.read_u16(addr.wrapping_add(2)) as u32) << 16)
    }
    #[inline] pub fn write_u32(&mut self, addr: u32, v: u32) {
        self.write_u16(addr, v as u16);
        self.write_u16(addr.wrapping_add(2), (v >> 16) as u16);
    }

    /// Traduce selector:offset a dirección lineal.
    #[inline]
    pub fn linear(&self, cpu: &Cpu386, seg_idx: u8, offset: u32) -> u32 {
        let seg = cpu.seg(seg_idx);
        if cpu.pe() {
            // en modo protegido usar base del descriptor
            seg.desc.base.wrapping_add(offset)
        } else {
            seg.desc.base.wrapping_add(offset & 0xFFFF)
        }
    }

    #[inline] pub fn read_u8_seg(&self, cpu: &Cpu386, seg: u8, off: u32) -> u8 {
        let a = self.linear(cpu, seg, off);
        self.read_u8(a)
    }
    #[inline] pub fn write_u8_seg(&mut self, cpu: &Cpu386, seg: u8, off: u32, v: u8) {
        let a = self.linear(cpu, seg, off);
        self.write_u8(a, v);
    }
    #[inline] pub fn read_u16_seg(&self, cpu: &Cpu386, seg: u8, off: u32) -> u16 {
        let a = self.linear(cpu, seg, off);
        self.read_u16(a)
    }
    #[inline] pub fn write_u16_seg(&mut self, cpu: &Cpu386, seg: u8, off: u32, v: u16) {
        let a = self.linear(cpu, seg, off);
        self.write_u16(a, v);
    }
    #[inline] pub fn read_u32_seg(&self, cpu: &Cpu386, seg: u8, off: u32) -> u32 {
        let a = self.linear(cpu, seg, off);
        self.read_u32(a)
    }
    #[inline] pub fn write_u32_seg(&mut self, cpu: &Cpu386, seg: u8, off: u32, v: u32) {
        let a = self.linear(cpu, seg, off);
        self.write_u32(a, v);
    }

    /// Lee un descriptor de GDT/LDT. selector -> SegDesc
    pub fn read_descriptor(&self, cpu: &Cpu386, selector: u16) -> Option<SegDesc> {
        let idx = (selector >> 3) as u32;
        let ti = (selector & 0x4) != 0; // 0=GDT, 1=LDT
        let (base, limit) = if ti {
            // LDT: por simplicidad usar GDTR/registro LDT si apunta a GDT
            // buscar descriptor de LDT en GDT
            let ldtr = cpu.ldtr;
            if ldtr == 0 { return None; }
            let lidx = (ldtr >> 3) as u32;
            let laddr = cpu.gdtr_base.wrapping_add(lidx * 8);
            let lo = self.read_u32(laddr);
            let hi = self.read_u32(laddr.wrapping_add(4));
            let lbase = ((lo >> 16) & 0xFFFF) | (((hi & 0xFF) as u32) << 16) | ((hi & 0xFF00_0000));
            let llim = (lo & 0xFFFF) | ((hi & 0xF_0000) as u32);
            (lbase, llim as u16)
        } else {
            (cpu.gdtr_base, cpu.gdtr_limit)
        };
        let offset = idx * 8;
        if offset + 8 > (limit as u32 + 1) && limit != 0xFFFF { return None; }
        let addr = base.wrapping_add(offset);
        let lo = self.read_u32(addr);
        let hi = self.read_u32(addr.wrapping_add(4));
        let base_addr = ((lo >> 16) & 0xFFFF) | (((hi & 0xFF) as u32) << 16) | ((hi & 0xFF00_0000));
        let mut lim = (lo & 0xFFFF) | (hi & 0x000F_0000);
        let access = ((hi >> 8) & 0xFF) as u8;
        let flags = ((hi >> 20) & 0xF) as u8;
        let is_32 = (flags & 0x4) != 0; // D/B
        let g = (flags & 0x8) != 0;
        if g { lim = (lim << 12) | 0xFFF; }
        Some(SegDesc { base: base_addr, limit: lim, access, is_32 })
    }

    pub fn write_descriptor(&mut self, cpu: &Cpu386, selector: u16, desc: SegDesc) {
        let idx = (selector >> 3) as u32;
        let base = cpu.gdtr_base;
        let addr = base.wrapping_add(idx * 8);
        let limit = desc.limit & 0xFFFF;
        let lo = (limit & 0xFFFF) | ((desc.base & 0xFFFF) << 16);
        let mut hi = ((desc.base >> 16) & 0xFF) | (((desc.access as u32) & 0xFF) << 8)
            | ((desc.limit >> 16) & 0xF) << 16 | ((desc.base >> 24) & 0xFF) << 24;
        if desc.is_32 { hi |= 1 << 22; } // D/B
        self.write_u32(addr, lo);
        self.write_u32(addr.wrapping_add(4), hi);
    }
}
