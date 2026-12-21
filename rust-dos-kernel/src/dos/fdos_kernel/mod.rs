pub mod structs;
pub mod memmgr;
pub mod task;
pub mod ioctl;
pub mod int21_fdos;

use crate::arch::serial::SerialPort;
use core::fmt::Write;

pub fn selftest() {
    let mem_ok = memmgr::selftest();
    let task_ok = task::selftest();
    let ioctl_ok = ioctl::selftest();
    let int21_ok = int21_fdos::selftest();
    let mut serial = SerialPort::com1();
    if mem_ok && task_ok && ioctl_ok && int21_ok {
        let _ = writeln!(serial, "[OK] FDOS Kernel Rust: PSP, MCB, SFT, IOCTL 44h, SDA 5D06h y EXEC 4Bh verificados");
    } else {
        let _ = writeln!(serial, "[ERR] FDOS Kernel Rust selftest mem={} task={} ioctl={} int21={}", mem_ok as u8, task_ok as u8, ioctl_ok as u8, int21_ok as u8);
    }
}
