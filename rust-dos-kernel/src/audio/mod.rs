pub mod ac97;
pub mod sb16;

use crate::arch::serial::SerialPort;
use core::fmt::Write;

static mut DETECTED: u8 = 0; // 0 ninguno, 1 AC97, 2 SB16

/// Nombre del hardware de sonido detectado.
pub fn detected() -> &'static str {
    match unsafe { DETECTED } { 1 => "AC97", 2 => "SB16", _ => "ninguno" }
}

pub fn init() {
    let mut s = SerialPort::com1();
    let ac97 = unsafe { ac97::Ac97::probe_and_init() };
    let sb16 = unsafe { sb16::Sb16::probe_and_init() };
    if ac97 {
        unsafe { DETECTED = 1; }
        let _ = writeln!(s, "[OK] Audio AC97/SB16: controlador de sonido inicializado (AC97)");
    } else if sb16 {
        unsafe { DETECTED = 2; }
        let _ = writeln!(s, "[OK] Audio AC97/SB16: controlador de sonido inicializado (SB16)");
    } else {
        let _ = writeln!(s, "[INFO] Audio AC97/SB16: no detectado (sin hardware de audio)");
    }
}
