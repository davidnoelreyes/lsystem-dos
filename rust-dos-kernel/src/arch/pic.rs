//! PIC 8259 remapeado a una base que no colisiona con INT 21h (0x21).
//!
//! El remapeo estándar (master=0x20, slave=0x28) hace que IRQ1 (teclado) caiga
//! en 0x21, que ya está ocupado por el servicio DOS. Por eso se usa:
//!   master -> 0x40 (IRQ0..IRQ7  = 0x40..0x47)
//!   slave  -> 0x48 (IRQ8..IRQ15 = 0x48..0x4F)

use super::io::{inb, outb, io_wait};

const PIC1_CMD: u16 = 0x20;
const PIC1_DATA: u16 = 0x21;
const PIC2_CMD: u16 = 0xA0;
const PIC2_DATA: u16 = 0xA1;

const ICW1_INIT: u8 = 0x10;
const ICW1_ICW4: u8 = 0x01;
const ICW4_8086: u8 = 0x01;
const EOI: u8 = 0x20;

pub const MASTER_OFFSET: u8 = 0x40;
pub const SLAVE_OFFSET: u8 = 0x48;

pub fn init() {
    unsafe {
        let mask1 = inb(PIC1_DATA);
        let mask2 = inb(PIC2_DATA);

        outb(PIC1_CMD, ICW1_INIT | ICW1_ICW4);
        io_wait();
        outb(PIC2_CMD, ICW1_INIT | ICW1_ICW4);
        io_wait();
        outb(PIC1_DATA, MASTER_OFFSET);
        io_wait();
        outb(PIC2_DATA, SLAVE_OFFSET);
        io_wait();
        outb(PIC1_DATA, 4); // slave en IRQ2
        io_wait();
        outb(PIC2_DATA, 2); // identidad en cascada
        io_wait();
        outb(PIC1_DATA, ICW4_8086);
        io_wait();
        outb(PIC2_DATA, ICW4_8086);
        io_wait();

        // Restaurar máscaras (por defecto todo enmascarado salvo lo que habilitemos).
        outb(PIC1_DATA, mask1);
        outb(PIC2_DATA, mask2);
    }
}

pub fn set_masks(master: u8, slave: u8) {
    unsafe {
        outb(PIC1_DATA, master);
        outb(PIC2_DATA, slave);
    }
}

pub fn eoi(irq: u8) {
    unsafe {
        if irq >= 8 {
            outb(PIC2_CMD, EOI);
        }
        outb(PIC1_CMD, EOI);
    }
}
