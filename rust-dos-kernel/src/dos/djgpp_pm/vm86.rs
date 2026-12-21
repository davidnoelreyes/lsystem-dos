//! VM86 / transición RM<->PM (base real, x86-first).

#[cfg(target_arch = "x86")]
pub unsafe fn enter_vm86_iretd() {
    // Ruta nativa x86: la transición real requiere frame IRET con VM=1.
    // Se implementa como punto de integración aislado (no llamado por boot).
    core::arch::asm!("nop");
}

#[cfg(target_arch = "x86_64")]
pub unsafe fn enter_vm86_iretd() {
    // En x86_64 no hay VM86; se requiere trampoline a modo real/compat.
    core::arch::asm!("nop");
}

pub fn supported() -> bool { cfg!(target_arch = "x86") }
