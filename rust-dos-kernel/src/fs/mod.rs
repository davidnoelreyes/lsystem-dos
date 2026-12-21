//! Capa de sistema de archivos del nucleo.

pub mod fat;
pub mod ntfs;
pub mod fat32_ext;
pub mod vfs;

/// Dispositivo de bloques con sectores de 512 bytes.
pub trait BlockDevice {
    fn read_sector(&mut self, lba: u64, buf: &mut [u8; 512]) -> Result<(), &'static str>;

    /// Escritura de un sector de 512 bytes (Hito 2: crear/escribir ficheros).
    fn write_sector(&mut self, lba: u64, buf: &[u8; 512]) -> Result<(), &'static str> {
        let _ = (lba, buf);
        Err("dispositivo de solo lectura")
    }
}

impl BlockDevice for alloc::boxed::Box<dyn BlockDevice> {
    fn read_sector(&mut self, lba: u64, buf: &mut [u8; 512]) -> Result<(), &'static str> {
        (**self).read_sector(lba, buf)
    }
    fn write_sector(&mut self, lba: u64, buf: &[u8; 512]) -> Result<(), &'static str> {
        (**self).write_sector(lba, buf)
    }
}
