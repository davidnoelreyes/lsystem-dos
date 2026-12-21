//! Registros visibles para DOS y wrapper `int 0x21`.
//!
//! `Regs` debe coincidir exactamente con la estructura que construye
//! `dos/int21.asm`: 11 campos de 64 bits (88 bytes) en este orden.

use core::arch::asm;

#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct Regs {
    pub rax: u64,
    pub rbx: u64,
    pub rcx: u64,
    pub rdx: u64,
    pub rsi: u64,
    pub rdi: u64,
    pub rbp: u64,
    pub rsp: u64,
    pub rflags: u64,
    pub ds: u64,
    pub es: u64,
}

impl Regs {
    pub const fn zero() -> Self {
        Self {
            rax: 0,
            rbx: 0,
            rcx: 0,
            rdx: 0,
            rsi: 0,
            rdi: 0,
            rbp: 0,
            rsp: 0,
            rflags: 0,
            ds: 0,
            es: 0,
        }
    }

    /// Crea una llamada con `AH = function` y el resto a cero.
    pub const fn with_ah(function: u8) -> Self {
        let mut r = Self::zero();
        r.rax = (function as u64) << 8;
        r
    }

    #[inline]
    pub fn ah(&self) -> u8 {
        (self.rax >> 8) as u8
    }
    #[inline]
    pub fn al(&self) -> u8 {
        self.rax as u8
    }
    #[inline]
    pub fn ax(&self) -> u16 {
        self.rax as u16
    }
    #[inline]
    pub fn set_al(&mut self, value: u8) {
        self.rax = (self.rax & !0xFFu64) | value as u64;
    }
    #[inline]
    pub fn set_ah(&mut self, value: u8) {
        self.rax = (self.rax & !0xFF00u64) | ((value as u64) << 8);
    }
    #[inline]
    pub fn set_ax(&mut self, value: u16) {
        self.rax = (self.rax & !0xFFFFu64) | value as u64;
    }
    #[inline]
    pub fn bx(&self) -> u16 {
        self.rbx as u16
    }
    #[inline]
    pub fn cx(&self) -> u16 {
        self.rcx as u16
    }
    #[inline]
    pub fn dx(&self) -> u16 {
        self.rdx as u16
    }
    #[inline]
    pub fn dl_byte(&self) -> u8 {
        self.rdx as u8
    }
    #[inline]
    pub fn si(&self) -> u16 {
        self.rsi as u16
    }
    #[inline]
    pub fn di(&self) -> u16 {
        self.rdi as u16
    }
    #[inline]
    pub fn ds(&self) -> u16 {
        self.ds as u16
    }
    #[inline]
    pub fn es(&self) -> u16 {
        self.es as u16
    }
    #[inline]
    pub fn set_dx(&mut self, value: u16) {
        self.rdx = (self.rdx & !0xFFFFu64) | value as u64;
    }
    #[inline]
    pub fn set_bx(&mut self, value: u16) {
        self.rbx = (self.rbx & !0xFFFFu64) | value as u64;
    }
    #[inline]
    pub fn set_cx(&mut self, value: u16) {
        self.rcx = (self.rcx & !0xFFFFu64) | value as u64;
    }

    /// CF=1 indica error en la convencion DOS; AX contiene el codigo.
    #[inline]
    pub fn set_carry(&mut self, error: bool) {
        const CF: u64 = 1 << 0;
        if error {
            self.rflags |= CF;
        } else {
            self.rflags &= !CF;
        }
    }

    #[inline]
    pub fn carry(&self) -> bool {
        self.rflags & (1 << 0) != 0
    }
}

/// Ejecuta de verdad `int 0x21` con los registros indicados.
///
/// El stub assembler guarda/modifica/recupera los registros, asi que los
/// cambios del servicio (AX, DX, flags) vuelven a `regs`.
pub fn raw_int21(regs: &mut Regs) {
    unsafe {
        asm!(
            "int 0x21",
            inout("rax") regs.rax => regs.rax,
            inout("rcx") regs.rcx => regs.rcx,
            inout("rdx") regs.rdx => regs.rdx,
            inout("rsi") regs.rsi => regs.rsi,
            inout("rdi") regs.rdi => regs.rdi,
            options(nostack)
        );
    }
}
