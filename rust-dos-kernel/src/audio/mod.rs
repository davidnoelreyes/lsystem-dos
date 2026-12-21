pub mod ac97;
pub mod sb16;

use crate::arch::serial::SerialPort;
use core::fmt::Write;

pub fn init() {
    let mut s = SerialPort::com1();
    let ac97 = unsafe { ac97::Ac97::probe_and_init() };
    let sb16 = unsafe { sb16::Sb16::probe_and_init() };
    if ac97 {
        let _ = writeln!(s, "[OK] Audio AC97/SB16: controlador de sonido inicializado (AC97)");
    } else if sb16 {
        let _ = writeln!(s, "[OK] Audio AC97/SB16: controlador de sonido inicializado (SB16)");
    } else {
        let _ = writeln!(s, "[INFO] Audio AC97/SB16: no detectado (sin hardware de audio)");
    }
}
