//! Monitor del sistema.
use alloc::string::String;
use alloc::vec::Vec;

pub struct SysMon {
    pub lines: Vec<String>,
}
impl SysMon {
    pub fn refresh(&mut self) {
        self.lines.clear();
        self.lines.push(String::from("L-SYSTEM DOS Monitor"));
        self.lines.push(String::from("CPU: x86_64 (QEMU/PC)"));
        self.lines.push(String::from("GUI: VESA 32bpp + compositor dirty-rects"));
        self.lines.push(String::from("Memoria: (ver boot log)"));
        self.lines.push(String::from("Red: e1000 + INT 60h (DHCP en boot si disponible)"));
        self.lines.push(String::from("Disco: IDE/AHCI/NVMe/VirtIO-blk (segun hardware)"));
    }
}
