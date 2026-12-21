#[cfg(target_arch = "x86_64")]
mod x64 {
//! IDT minima de 64 bits para el Hito 2.
//!
//! Solo se instala de verdad el vector `0x21` (INT 21h). El resto de vectores
//! apuntan a `spurious_stub` (IRETQ) para que una interrupcion inesperada no
//! destruya el estado del kernel. Las interrupciones de hardware permanecen
//! deshabilitadas (IF=0) hasta el Hito 3; las llamadas `int 0x21` funcionan
//! igualmente porque son interrupciones por software.

use core::arch::asm;

#[repr(C)]
#[derive(Clone, Copy)]
struct IdtEntry {
    offset_low: u16,
    selector: u16,
    ist: u8,
    type_attr: u8,
    offset_mid: u16,
    offset_high: u32,
    zero: u32,
}

impl IdtEntry {
    const fn empty() -> Self {
        Self {
            offset_low: 0,
            selector: 0,
            ist: 0,
            type_attr: 0,
            offset_mid: 0,
            offset_high: 0,
            zero: 0,
        }
    }

    fn gate(address: u64, type_attr: u8) -> Self {
        Self {
            offset_low: address as u16,
            selector: 0x08, // codigo 64 bits de boot/boot.asm
            ist: 0,
            type_attr,
            offset_mid: (address >> 16) as u16,
            offset_high: (address >> 32) as u32,
            zero: 0,
        }
    }
}

#[repr(C, packed)]
struct Idtr {
    limit: u16,
    base: u64,
}

static mut IDT: [IdtEntry; 256] = [IdtEntry::empty(); 256];
static mut IDTR: Idtr = Idtr { limit: 0, base: 0 };

extern "C" {
    fn int21_stub();
    fn spurious_stub();
    fn irq0_stub();
    fn irq1_stub();
    fn irq12_stub();
    fn exc0_stub(); fn exc1_stub(); fn exc2_stub(); fn exc3_stub(); fn exc4_stub();
    fn exc5_stub(); fn exc6_stub(); fn exc7_stub(); fn exc8_stub(); fn exc9_stub();
    fn exc10_stub(); fn exc11_stub(); fn exc12_stub(); fn exc13_stub(); fn exc14_stub();
    fn exc15_stub(); fn exc16_stub(); fn exc17_stub(); fn exc18_stub(); fn exc19_stub();
}

/// Instala la IDT y el vector INT 21h. Debe llamarse una sola vez desde
/// `kernel_main`, antes de cualquier `int 0x21` o de habilitar interrupciones.
pub fn init() {
    unsafe {
        // 0x8E: presente, DPL=0, interrupt gate de 64 bits.
        let spurious = IdtEntry::gate(spurious_stub as *const () as u64, 0x8E);
        let idt_ptr = core::ptr::addr_of_mut!(IDT) as *mut IdtEntry;
        for i in 0..256 {
            *idt_ptr.add(i) = spurious;
        }
        // 0xEE: presente, DPL=3, interrupt gate de 64 bits.
        *idt_ptr.add(0x21) = IdtEntry::gate(int21_stub as *const () as u64, 0xEE);
        // Puertas DPL=3 para DJGPP PM (INT 10/20/31/60) - stub seguro iretq
        *idt_ptr.add(0x10) = IdtEntry::gate(spurious_stub as *const () as u64, 0xEE);
        *idt_ptr.add(0x20) = IdtEntry::gate(spurious_stub as *const () as u64, 0xEE);
        *idt_ptr.add(0x31) = IdtEntry::gate(spurious_stub as *const () as u64, 0xEE);
        *idt_ptr.add(0x60) = IdtEntry::gate(spurious_stub as *const () as u64, 0xEE);

        // Excepciones CPU (0-19).
        let excs: [u64; 20] = [
            exc0_stub as *const () as u64, exc1_stub as *const () as u64, exc2_stub as *const () as u64,
            exc3_stub as *const () as u64, exc4_stub as *const () as u64, exc5_stub as *const () as u64,
            exc6_stub as *const () as u64, exc7_stub as *const () as u64, exc8_stub as *const () as u64,
            exc9_stub as *const () as u64, exc10_stub as *const () as u64, exc11_stub as *const () as u64,
            exc12_stub as *const () as u64, exc13_stub as *const () as u64, exc14_stub as *const () as u64,
            exc15_stub as *const () as u64, exc16_stub as *const () as u64, exc17_stub as *const () as u64,
            exc18_stub as *const () as u64, exc19_stub as *const () as u64,
        ];
        for (i, &addr) in excs.iter().enumerate() {
            *idt_ptr.add(i) = IdtEntry::gate(addr, 0x8E);
        }

        // IRQs hardware: PIC remapeado a 0x40 (master) / 0x48 (slave).
        *idt_ptr.add(0x40) = IdtEntry::gate(irq0_stub as *const () as u64, 0x8E); // PIT
        *idt_ptr.add(0x41) = IdtEntry::gate(irq1_stub as *const () as u64, 0x8E); // teclado
        *idt_ptr.add(0x4C) = IdtEntry::gate(irq12_stub as *const () as u64, 0x8E); // ratón

        IDTR = Idtr {
            limit: (core::mem::size_of::<[IdtEntry; 256]>() - 1) as u16,
            base: idt_ptr as u64,
        };
        asm!(
            "lidt [{}]",
            in(reg) core::ptr::addr_of!(IDTR),
            options(nostack, nomem)
        );
    }
}

pub fn enable_interrupts() {
    unsafe { asm!("sti", options(nostack, nomem)); }
}

/// Ajusta DPL=3 en una puerta IDT (para syscalls desde Ring3).
pub fn set_gate_dpl3(vector: usize) {
    unsafe {
        let idt_ptr = core::ptr::addr_of_mut!(IDT) as *mut IdtEntry;
        let e = &mut *idt_ptr.add(vector);
        // type_attr: P(1)=1, DPL(2)=3, S=0, type=0xE (interrupt gate) => 0xEE
        e.type_attr = (e.type_attr & 0x1F) | (3 << 5);
    }
}

}

#[cfg(target_arch = "x86_64")]
pub use x64::{init, enable_interrupts, set_gate_dpl3};


#[repr(C, packed)]
#[derive(Clone, Copy)]
struct IdtEntryRaw { offset_lo: u16, selector: u16, ist: u8, type_attr: u8, offset_mid: u16, offset_hi: u32, zero: u32 }
impl IdtEntryRaw {
    const fn missing() -> Self { Self { offset_lo:0, selector:0, ist:0, type_attr:0, offset_mid:0, offset_hi:0, zero:0 } }
    fn gate(handler: u64, type_attr: u8) -> Self {
        Self { offset_lo: handler as u16, selector: 0x08, ist:0, type_attr, offset_mid: (handler>>16) as u16, offset_hi: (handler>>32) as u32, zero:0 }
    }
}

pub fn install_djgpp_pm_gates() {
    #[repr(C, packed)]
    struct Idtr { limit: u16, base: u64 }
    let mut idtr = Idtr { limit: 0, base: 0 };
    unsafe { core::arch::asm!("sidt [{}]", in(reg) &mut idtr, options(nostack, preserves_flags)); }
    let idt = idtr.base as *mut IdtEntryRaw;
    unsafe {
        *idt.add(0x10) = IdtEntryRaw::gate(crate::dos::djgpp_pm::idt_handlers::djgpp_int10_stub as *const () as u64, 0xEE);
        *idt.add(0x20) = IdtEntryRaw::gate(crate::dos::djgpp_pm::idt_handlers::djgpp_int20_stub as *const () as u64, 0xEE);
        *idt.add(0x21) = IdtEntryRaw::gate(crate::dos::djgpp_pm::idt_handlers::djgpp_int21_stub as *const () as u64, 0xEE);
        *idt.add(0x31) = IdtEntryRaw::gate(crate::dos::djgpp_pm::idt_handlers::djgpp_int31_stub as *const () as u64, 0xEE);
        *idt.add(0x60) = IdtEntryRaw::gate(crate::dos::djgpp_pm::idt_handlers::djgpp_int60_stub as *const () as u64, 0xEE);
    }
}
