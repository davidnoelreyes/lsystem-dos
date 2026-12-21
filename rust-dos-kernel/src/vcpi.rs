//! Fase 2: VCPI (INT 67h AH=DEh) - estructuras y handler real (base).

use crate::arch::io::{inb, outb};

#[repr(C, packed)]
#[derive(Clone, Copy, Default)]
pub struct VcpiRegs { pub ax:u16, pub bx:u16, pub cx:u16, pub dx:u16, pub si:u16, pub di:u16, pub es:u16 }

pub static mut VCPI_PRESENT: bool = true;
static mut VCPI_PAGES: [u32; 256] = [0; 256];
static mut VCPI_PAGE_COUNT: usize = 0;

pub fn handle_int67(regs: &mut VcpiRegs) -> bool {
    let ah = (regs.ax >> 8) as u8;
    let al = (regs.ax & 0xFF) as u8;
    if ah != 0xDE { return false; }
    unsafe {
        match al {
            0x00 => { // VCPI presence detection
                regs.ax = 0x0000; // present
                regs.bx = 0x0100; // version 1.0
                true
            }
            0x01 => { // Get Protected Mode Interface
                // DI: page table offset, ES:DI points to 3 GDT entries + page table
                // Base real mínima: reportar éxito y valores dummy seguros.
                regs.di = 0;
                regs.si = 0; // page table first entry
                regs.ax = 0;
                true
            }
            0x03 => { // allocate 4K page
                let phys = 0x0200_0000u32 + (VCPI_PAGE_COUNT as u32) * 0x1000;
                VCPI_PAGES[VCPI_PAGE_COUNT % 256] = phys;
                VCPI_PAGE_COUNT += 1;
                regs.dx = (phys >> 16) as u16; // high bits
                regs.ax = 0;
                true
            }
            0x04 => { // free page
                regs.ax = 0;
                true
            }
            0x05 => { // allocate pages count in CX
                regs.ax = 0;
                regs.dx = 0x0200;
                true
            }
            0x0C => { // switch to protected mode
                regs.ax = 0; // stub: caller must provide full structure
                true
            }
            _ => { regs.ax = 0x84; true } // unsupported
        }
    }
}
