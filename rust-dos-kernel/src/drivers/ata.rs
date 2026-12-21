//! Driver ATA PIO (LBA28) para el disco primario maestro (IDE 0x1F0).
//! Implementa el trait `BlockDevice` que consume el driver FAT.

use crate::arch::io::{inb, inw, outb, outw};
use crate::fs::BlockDevice;

const IO_BASE: u16 = 0x1F0;
const CTRL_BASE: u16 = 0x3F6;

const REG_DATA: u16 = 0;
const REG_ERROR: u16 = 1;
const REG_SECCOUNT: u16 = 2;
const REG_LBA0: u16 = 3;
const REG_LBA1: u16 = 4;
const REG_LBA2: u16 = 5;
const REG_DEVICE: u16 = 6;
const REG_STATUS: u16 = 7;
const REG_COMMAND: u16 = 7;

const SR_ERR: u8 = 0x01;
const SR_DRQ: u8 = 0x08;
const SR_BSY: u8 = 0x80;

pub struct AtaDrive {
    io: u16,
    ctrl: u16,
    model: [u8; 40],
    model_len: usize,
    sectors: u32,
}

impl AtaDrive {
    /// Detecta el disco primario maestro con IDENTIFY DEVICE.
    pub fn probe_primary_master() -> Option<Self> {
        let io = IO_BASE;
        let ctrl = CTRL_BASE;

        unsafe {
            // nIEN = 1, sin interrupciones (el kernel del Hito 1 sondea por polling)
            outb(ctrl, 0x02);
            outb(io + REG_DEVICE, 0xA0);
            for _ in 0..4 {
                let _ = inb(ctrl);
            }
            outb(io + REG_SECCOUNT, 0);
            outb(io + REG_LBA0, 0);
            outb(io + REG_LBA1, 0);
            outb(io + REG_LBA2, 0);
            outb(io + REG_COMMAND, 0xEC); // IDENTIFY DEVICE
            for _ in 0..4 {
                let _ = inb(ctrl);
            }
            let mut status = inb(io + REG_STATUS);
            if status == 0 || status == 0xFF || status == 0x7F {
                return None; // no hay dispositivo / bus flotante
            }

            // Esperar a que BSY se limpie
            let mut guard = 0u32;
            while status & SR_BSY != 0 && guard < 1_000_000 {
                guard += 1;
                status = inb(io + REG_STATUS);
            }

            // Firma ATAPI (LBA1/LBA2 distintos de cero): no es un disco ATA
            let lba1 = inb(io + REG_LBA1);
            let lba2 = inb(io + REG_LBA2);
            if lba1 != 0 || lba2 != 0 {
                return None;
            }

            // Esperar DRQ o ERR
            guard = 0;
            loop {
                status = inb(io + REG_STATUS);
                if status & SR_ERR != 0 {
                    return None;
                }
                if status & SR_BSY == 0 && status & SR_DRQ != 0 {
                    break;
                }
                guard += 1;
                if guard > 2_000_000 {
                    return None;
                }
            }
            let _ = inb(io + REG_ERROR);

            let mut ident = [0u16; 256];
            for word in ident.iter_mut() {
                *word = inw(io + REG_DATA);
            }

            // Modelo: palabras 27..47, cada una big-endian dentro de la palabra
            let mut model = [0u8; 40];
            for i in 0..20 {
                let w = ident[27 + i];
                model[i * 2] = (w >> 8) as u8;
                model[i * 2 + 1] = (w & 0xFF) as u8;
            }
            let mut model_len = 40;
            while model_len > 0 && (model[model_len - 1] == b' ' || model[model_len - 1] == 0) {
                model_len -= 1;
            }

            let sectors = (ident[60] as u32) | ((ident[61] as u32) << 16);
            if sectors == 0 {
                return None;
            }

            Some(Self {
                io,
                ctrl,
                model,
                model_len,
                sectors,
            })
        }
    }

    pub fn model(&self) -> &str {
        core::str::from_utf8(&self.model[..self.model_len]).unwrap_or("(desconocido)")
    }

    pub fn sectors(&self) -> u32 {
        self.sectors
    }

    fn wait_not_busy(&self) -> Result<(), &'static str> {
        for _ in 0..500_000 {
            let status = unsafe { inb(self.io + REG_STATUS) };
            if status == 0xFF { return Err("ATA: bus flotante"); }
            if status & SR_BSY == 0 {
                return Ok(());
            }
        }
        Err("ATA: tiempo de espera agotado (BSY)")
    }

    fn read_sector_inner(&mut self, lba: u32, buf: &mut [u8; 512]) -> Result<(), &'static str> {
        if lba >= self.sectors {
            return Err("ATA: LBA fuera de rango");
        }
        unsafe {
            self.wait_not_busy()?;
            outb(self.io + REG_DEVICE, 0xE0 | ((lba >> 24) & 0x0F) as u8);
            for _ in 0..4 {
                let _ = inb(self.ctrl);
            }
            outb(self.io + REG_SECCOUNT, 1);
            outb(self.io + REG_LBA0, (lba & 0xFF) as u8);
            outb(self.io + REG_LBA1, ((lba >> 8) & 0xFF) as u8);
            outb(self.io + REG_LBA2, ((lba >> 16) & 0xFF) as u8);
            outb(self.io + REG_COMMAND, 0x20); // READ SECTORS (PIO)
            for _ in 0..4 {
                let _ = inb(self.ctrl);
            }

            let mut guard = 0u32;
            loop {
                let status = inb(self.io + REG_STATUS);
                if status == 0 || status == 0xFF { return Err("ATA: dispositivo no responde"); }
                if status & SR_ERR != 0 {
                    return Err("ATA: error de lectura (ERR)");
                }
                if status & SR_BSY == 0 && status & SR_DRQ != 0 {
                    break;
                }
                guard += 1;
                if guard > 500_000 {
                    return Err("ATA: tiempo de espera agotado (DRQ)");
                }
            }

            for i in 0..256 {
                let word = inw(self.io + REG_DATA);
                buf[i * 2] = (word & 0xFF) as u8;
                buf[i * 2 + 1] = (word >> 8) as u8;
            }
        }
        Ok(())
    }
}

impl AtaDrive {
    /// WRITE SECTORS (PIO) de un sector en LBA28.
    fn write_sector_inner(&mut self, lba: u32, buf: &[u8; 512]) -> Result<(), &'static str> {
        if lba >= self.sectors {
            return Err("ATA: LBA fuera de rango al escribir");
        }
        unsafe {
            self.wait_not_busy()?;
            outb(self.io + REG_DEVICE, 0xE0 | ((lba >> 24) & 0x0F) as u8);
            for _ in 0..4 {
                let _ = inb(self.ctrl);
            }
            outb(self.io + REG_SECCOUNT, 1);
            outb(self.io + REG_LBA0, (lba & 0xFF) as u8);
            outb(self.io + REG_LBA1, ((lba >> 8) & 0xFF) as u8);
            outb(self.io + REG_LBA2, ((lba >> 16) & 0xFF) as u8);
            outb(self.io + REG_COMMAND, 0x30); // WRITE SECTORS (PIO)
            for _ in 0..4 {
                let _ = inb(self.ctrl);
            }

            let mut guard = 0u32;
            loop {
                let status = inb(self.io + REG_STATUS);
                if status & SR_ERR != 0 {
                    return Err("ATA: error de escritura (ERR)");
                }
                if status & SR_BSY == 0 && status & SR_DRQ != 0 {
                    break;
                }
                guard += 1;
                if guard > 2_000_000 {
                    return Err("ATA: tiempo de espera agotado (DRQ de escritura)");
                }
            }

            for i in 0..256 {
                let word = u16::from_le_bytes([buf[i * 2], buf[i * 2 + 1]]);
                outw(self.io + REG_DATA, word);
            }

            // Esperar a que termine la escritura; BSY se limpia y DRQ se baja.
            guard = 0;
            loop {
                let status = inb(self.io + REG_STATUS);
                if status & SR_ERR != 0 {
                    return Err("ATA: error tras escribir el sector");
                }
                if status & SR_BSY == 0 {
                    break;
                }
                guard += 1;
                if guard > 2_000_000 {
                    return Err("ATA: tiempo de espera agotado tras escribir");
                }
            }
        }
        Ok(())
    }
}

impl BlockDevice for AtaDrive {
    fn read_sector(&mut self, lba: u64, buf: &mut [u8; 512]) -> Result<(), &'static str> {
        if lba > u32::MAX as u64 {
            return Err("ATA: LBA fuera del limite LBA28");
        }
        self.read_sector_inner(lba as u32, buf)
    }

    fn write_sector(&mut self, lba: u64, buf: &[u8; 512]) -> Result<(), &'static str> {
        if lba > u32::MAX as u64 {
            return Err("ATA: LBA fuera del limite LBA28");
        }
        self.write_sector_inner(lba as u32, buf)
    }
}
