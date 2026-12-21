//! Driver minimo de UART 16550 en COM1 (0x3F8) para salida de diagnostico.

use super::io::{inb, outb};
use core::fmt;

const COM1: u16 = 0x3F8;

pub struct SerialPort {
    base: u16,
}

impl SerialPort {
    pub const fn com1() -> Self {
        Self { base: COM1 }
    }

    /// Inicializa el UART a 115200 baudios, 8N1, FIFO activada.
    pub fn init(&mut self) {
        unsafe {
            outb(self.base + 1, 0x00); // deshabilitar interrupciones
            outb(self.base + 3, 0x80); // DLAB = 1
            outb(self.base + 0, 0x01); // divisor 1 -> 115200 baudios
            outb(self.base + 1, 0x00);
            outb(self.base + 3, 0x03); // 8 bits, sin paridad, 1 stop
            outb(self.base + 2, 0xC7); // FIFO on, clear, umbral 14 B
            outb(self.base + 4, 0x0B); // DTR, RTS, OUT2
        }
    }

    fn wait_tx_empty(&self) {
        for _ in 0..200_000 {
            if unsafe { inb(self.base + 5) } & 0x20 != 0 {
                return;
            }
        }
    }

    /// Escribe un byte crudo (sin traducir `\n`).
    pub fn write_raw(&mut self, byte: u8) {
        self.wait_tx_empty();
        unsafe { outb(self.base, byte) };
    }
}

impl fmt::Write for SerialPort {
    fn write_str(&mut self, s: &str) -> fmt::Result {
        for byte in s.bytes() {
            if byte == b'\n' {
                self.write_raw(b'\r');
            }
            self.write_raw(byte);
        }
        Ok(())
    }
}
