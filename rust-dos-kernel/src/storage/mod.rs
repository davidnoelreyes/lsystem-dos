pub mod ide;
pub mod ahci;
pub mod nvme;
pub mod virtio_blk;
pub mod usb_msc;
pub mod partition;
pub mod probe;
pub mod selftest;

#[derive(Clone, Copy, Debug)]
pub struct BlockDeviceInfo {
    pub name: &'static str,
    pub sector_size: u32,
    pub total_sectors: u64,
    pub writable: bool,
}

pub trait BlockDevice {
    fn info(&self) -> BlockDeviceInfo;
    fn read_sectors(&mut self, lba: u64, count: u32, out: &mut [u8]) -> Result<(), &'static str>;
    fn write_sectors(&mut self, lba: u64, count: u32, data: &[u8]) -> Result<(), &'static str>;
}

#[derive(Clone, Copy, Debug)]
pub enum FsKind { Fat12, Fat16, Fat32, Ntfs, Unknown }

#[derive(Clone, Copy, Debug)]
pub struct Partition {
    pub index: u8,
    pub lba_start: u64,
    pub sectors: u64,
    pub kind: FsKind,
    pub bootable: bool,
}

