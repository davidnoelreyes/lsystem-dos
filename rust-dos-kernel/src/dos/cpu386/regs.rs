//! Registros CPU 386 para L-SYSTEM DOS (no_std).

#[derive(Clone, Copy, Debug, Default)]
pub struct SegDesc {
    pub base: u32,
    pub limit: u32,
    pub access: u8,
    pub is_32: bool,
}

impl SegDesc {
    pub fn real_mode(seg: u16) -> Self {
        Self { base: (seg as u32) << 4, limit: 0xFFFF, access: 0x93, is_32: false }
    }
    pub fn flat_code() -> Self { Self { base: 0, limit: 0xFFFF_FFFF, access: 0x9B, is_32: true } }
    pub fn flat_data() -> Self { Self { base: 0, limit: 0xFFFF_FFFF, access: 0x93, is_32: true } }
}

#[derive(Clone, Copy, Debug, Default)]
pub struct SegReg {
    pub sel: u16,
    pub desc: SegDesc,
}

impl SegReg {
    pub fn real(seg: u16) -> Self { Self { sel: seg, desc: SegDesc::real_mode(seg) } }
}

#[derive(Clone, Copy, Debug)]
pub struct Cpu386 {
    pub eax: u32, pub ebx: u32, pub ecx: u32, pub edx: u32,
    pub esi: u32, pub edi: u32, pub ebp: u32, pub esp: u32,
    pub eip: u32,
    pub eflags: u32,
    pub cs: SegReg, pub ds: SegReg, pub es: SegReg,
    pub fs: SegReg, pub gs: SegReg, pub ss: SegReg,
    pub cr0: u32, pub cr2: u32, pub cr3: u32,
    pub gdtr_base: u32, pub gdtr_limit: u16,
    pub idtr_base: u32, pub idtr_limit: u16,
    pub ldtr: u16,
    pub halted: bool,
    pub fault: bool,
}

impl Cpu386 {
    pub fn new_real() -> Self {
        Self {
            eax:0, ebx:0, ecx:0, edx:0, esi:0, edi:0, ebp:0, esp:0,
            eip:0x100,
            eflags:0x202,
            cs: SegReg::real(0), ds: SegReg::real(0), es: SegReg::real(0),
            fs: SegReg::real(0), gs: SegReg::real(0), ss: SegReg::real(0),
            cr0:0, cr2:0, cr3:0,
            gdtr_base:0, gdtr_limit:0,
            idtr_base:0, idtr_limit:0,
            ldtr:0,
            halted:false, fault:false,
        }
    }

    #[inline] pub fn pe(&self) -> bool { (self.cr0 & 1) != 0 }
    #[inline] pub fn cf(&self) -> bool { (self.eflags & 1) != 0 }
    #[inline] pub fn zf(&self) -> bool { (self.eflags & 0x40) != 0 }
    #[inline] pub fn sf(&self) -> bool { (self.eflags & 0x80) != 0 }
    #[inline] pub fn of(&self) -> bool { (self.eflags & 0x800) != 0 }
    #[inline] pub fn df(&self) -> bool { (self.eflags & 0x400) != 0 }
    #[inline] pub fn af(&self) -> bool { (self.eflags & 0x10) != 0 }
    #[inline] pub fn pf(&self) -> bool { (self.eflags & 0x4) != 0 }
    #[inline] pub fn iflag(&self) -> bool { (self.eflags & 0x200) != 0 }

    #[inline] pub fn set_cf(&mut self, v: bool) { if v { self.eflags |= 1; } else { self.eflags &= !1; } }
    #[inline] pub fn set_zf(&mut self, v: bool) { if v { self.eflags |= 0x40; } else { self.eflags &= !0x40; } }
    #[inline] pub fn set_sf(&mut self, v: bool) { if v { self.eflags |= 0x80; } else { self.eflags &= !0x80; } }
    #[inline] pub fn set_of(&mut self, v: bool) { if v { self.eflags |= 0x800; } else { self.eflags &= !0x800; } }
    #[inline] pub fn set_af(&mut self, v: bool) { if v { self.eflags |= 0x10; } else { self.eflags &= !0x10; } }
    #[inline] pub fn set_pf(&mut self, v: bool) { if v { self.eflags |= 0x4; } else { self.eflags &= !0x4; } }

    #[inline] pub fn set_zs32(&mut self, v: u32) {
        self.set_zf(v == 0);
        self.set_sf((v as i32) < 0);
        self.set_pf(((v as u8).count_ones() & 1) == 0);
    }
    #[inline] pub fn set_zs16(&mut self, v: u16) {
        self.set_zf(v == 0);
        self.set_sf((v as i16) < 0);
        self.set_pf(((v as u8).count_ones() & 1) == 0);
    }
    #[inline] pub fn set_zs8(&mut self, v: u8) {
        self.set_zf(v == 0);
        self.set_sf((v as i8) < 0);
        self.set_pf((v.count_ones() & 1) == 0);
    }

    #[inline] pub fn get_reg32(&self, r: u8) -> u32 {
        match r & 7 { 0=>self.eax,1=>self.ecx,2=>self.edx,3=>self.ebx,4=>self.esp,5=>self.ebp,6=>self.esi,_=>self.edi }
    }
    #[inline] pub fn set_reg32(&mut self, r: u8, v: u32) {
        match r & 7 { 0=>self.eax=v,1=>self.ecx=v,2=>self.edx=v,3=>self.ebx=v,4=>self.esp=v,5=>self.ebp=v,6=>self.esi=v,_=>self.edi=v }
    }
    #[inline] pub fn get_reg16(&self, r: u8) -> u16 { self.get_reg32(r) as u16 }
    #[inline] pub fn set_reg16(&mut self, r: u8, v: u16) {
        match r & 7 {
            0=>self.eax=(self.eax&0xFFFF_0000)|(v as u32),
            1=>self.ecx=(self.ecx&0xFFFF_0000)|(v as u32),
            2=>self.edx=(self.edx&0xFFFF_0000)|(v as u32),
            3=>self.ebx=(self.ebx&0xFFFF_0000)|(v as u32),
            4=>self.esp=(self.esp&0xFFFF_0000)|(v as u32),
            5=>self.ebp=(self.ebp&0xFFFF_0000)|(v as u32),
            6=>self.esi=(self.esi&0xFFFF_0000)|(v as u32),
            _=>self.edi=(self.edi&0xFFFF_0000)|(v as u32),
        }
    }
    #[inline] pub fn get_reg8(&self, r: u8) -> u8 {
        match r & 7 {
            0=>self.eax as u8, 1=>self.ecx as u8, 2=>self.edx as u8, 3=>self.ebx as u8,
            4=>(self.eax>>8) as u8, 5=>(self.ecx>>8) as u8, 6=>(self.edx>>8) as u8, _=>(self.ebx>>8) as u8,
        }
    }
    #[inline] pub fn set_reg8(&mut self, r: u8, v: u8) {
        match r & 7 {
            0=>self.eax=(self.eax&0xFFFF_FF00)|(v as u32),
            1=>self.ecx=(self.ecx&0xFFFF_FF00)|(v as u32),
            2=>self.edx=(self.edx&0xFFFF_FF00)|(v as u32),
            3=>self.ebx=(self.ebx&0xFFFF_FF00)|(v as u32),
            4=>self.eax=(self.eax&0xFFFF_00FF)|((v as u32)<<8),
            5=>self.ecx=(self.ecx&0xFFFF_00FF)|((v as u32)<<8),
            6=>self.edx=(self.edx&0xFFFF_00FF)|((v as u32)<<8),
            _=>self.ebx=(self.ebx&0xFFFF_00FF)|((v as u32)<<8),
        }
    }

    #[inline] pub fn seg(&self, idx: u8) -> &SegReg {
        match idx { 0=>&self.es,1=>&self.cs,2=>&self.ss,3=>&self.ds,4=>&self.fs,_=>&self.gs }
    }
    #[inline] pub fn seg_mut(&mut self, idx: u8) -> &mut SegReg {
        match idx { 0=>&mut self.es,1=>&mut self.cs,2=>&mut self.ss,3=>&mut self.ds,4=>&mut self.fs,_=>&mut self.gs }
    }
    #[inline] pub fn set_sreg(&mut self, idx: u8, val: u16, mem: &super::mem::LinearMem) {
        let pe = self.pe();
        let desc = if pe {
            mem.read_descriptor(self, val).unwrap_or(SegDesc { base: (val as u32)<<4, limit: 0xFFFF, access: 0x93, is_32:false })
        } else {
            SegDesc::real_mode(val)
        };
        let s = self.seg_mut(idx);
        s.sel = val;
        s.desc = desc;
    }
}
