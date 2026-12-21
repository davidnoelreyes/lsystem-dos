//! Utilidades de CPU.

use core::arch::asm;

/// Detiene el CPU en un bucle seguro (interrupciones deshabilitadas).
pub fn halt_loop() -> ! {
    loop {
        unsafe {
            asm!("cli; hlt", options(nomem, nostack));
        }
    }
}

/// Espera a la siguiente interrupcion.
#[inline]
pub fn hlt() {
    unsafe { asm!("hlt", options(nomem, nostack)); }
}

/// Reinicio por controlador 8042 (fallback triple fault).
pub fn reboot() -> ! {
    unsafe { crate::arch::io::outb(0x64, 0xFE); }
    // fallback
    unsafe { asm!("lidt [{}]", in(reg) &0u64, options(readonly, nostack, preserves_flags)); }
    unsafe { asm!("ud2", options(nomem, nostack)); }
    loop { hlt(); }
}
