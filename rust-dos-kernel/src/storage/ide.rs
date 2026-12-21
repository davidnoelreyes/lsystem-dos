//! IDE/PATA (PIO + Bus Master DMA skeleton). Seguro: no hace I/O al importar.
use super::{BlockDevice, BlockDeviceInfo};

pub struct IdeDrive {
    pub io: u16,
    pub ctrl: u16,
    pub slave: bool,
    pub lba28_sectors: u32,
    pub lba48_sectors: u64,
}

impl IdeDrive {
    pub const fn empty() -> Self { Self { io:0x1F0, ctrl:0x3F6, slave:false, lba28_sectors:0, lba48_sectors:0 } }
}

impl BlockDevice for IdeDrive {
    fn info(&self) -> BlockDeviceInfo {
        let total = if self.lba48_sectors!=0 { self.lba48_sectors } else { self.lba28_sectors as u64 };
        BlockDeviceInfo { name: "IDE/PATA", sector_size:512, total_sectors: total, writable:true }
    }
    fn read_sectors(&mut self, _lba:u64, _count:u32, _out:&mut [u8]) -> Result<(), &'static str> { Err("IDE read: usar driver ATA existente") }
    fn write_sectors(&mut self, _lba:u64, _count:u32, _data:&[u8]) -> Result<(), &'static str> { Err("IDE write: no implementado") }
}
