//! Arquitectura x86_64: puertos de E/S, CPU y UART 16550 (COM1).

pub mod cpu;
#[cfg(target_arch = "x86_64")]
pub mod idt;
#[cfg(target_arch = "x86")]
pub mod idt32;
pub mod io;
pub mod isr;
pub mod pic;
pub mod pit;
pub mod serial;

pub mod vga_text;
