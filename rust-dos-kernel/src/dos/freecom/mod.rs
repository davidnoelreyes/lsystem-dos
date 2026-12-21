pub mod env;
pub mod prompt;
pub mod batch;
pub mod cmds;
pub mod shell;

use crate::arch::serial::SerialPort;
use core::fmt::Write;

pub fn selftest() {
    let ok = shell::selftest();
    let mut s = SerialPort::com1();
    if ok {
        let _ = writeln!(s, "[OK] L-SYSTEM Shell: Batch (IF/FOR/GOTO/CALL), redirecciones, pipes y comandos internos activos");
    } else {
        let _ = writeln!(s, "[ERR] L-SYSTEM Shell selftest fallo");
    }
}
