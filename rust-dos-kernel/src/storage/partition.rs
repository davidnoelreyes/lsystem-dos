//! MBR/GPT partition parsing.
use super::{Partition, FsKind};

pub fn parse_mbr(sector0: &[u8]) -> [Option<Partition>; 4] {
    let mut out = [None; 4];
    if sector0.len() < 512 || sector0[510] != 0x55 || sector0[511] != 0xAA { return out; }
    for i in 0..4 {
        let off = 446 + i*16;
        let ptype = sector0[off+4];
        let lba = u32::from_le_bytes([sector0[off+8],sector0[off+9],sector0[off+10],sector0[off+11]]) as u64;
        let sectors = u32::from_le_bytes([sector0[off+12],sector0[off+13],sector0[off+14],sector0[off+15]]) as u64;
        if ptype == 0 || sectors == 0 { continue; }
        let kind = match ptype {
            0x01 => FsKind::Fat12,
            0x04|0x06|0x0E => FsKind::Fat16,
            0x0B|0x0C => FsKind::Fat32,
            0x07 => FsKind::Ntfs,
            _ => FsKind::Unknown,
        };
        out[i] = Some(Partition { index:i as u8, lba_start:lba, sectors, kind, bootable: sector0[off]==0x80 });
    }
    out
}

#[repr(C, packed)]
#[derive(Clone, Copy, Default)]
pub struct GptHeader {
    pub signature: [u8;8],
    pub revision: u32,
    pub header_size: u32,
    pub crc32: u32,
    pub reserved: u32,
    pub current_lba: u64,
    pub backup_lba: u64,
    pub first_usable_lba: u64,
    pub last_usable_lba: u64,
    pub disk_guid: [u8;16],
    pub part_entry_lba: u64,
    pub num_part_entries: u32,
    pub part_entry_size: u32,
    pub part_entries_crc32: u32,
}

pub fn parse_gpt_header(sector1: &[u8]) -> Option<GptHeader> {
    if sector1.len() < 92 { return None; }
    if &sector1[0..8] != b"EFI PART" { return None; }
    let mut h = GptHeader::default();
    h.signature.copy_from_slice(&sector1[0..8]);
    h.revision = u32::from_le_bytes([sector1[8],sector1[9],sector1[10],sector1[11]]);
    h.header_size = u32::from_le_bytes([sector1[12],sector1[13],sector1[14],sector1[15]]);
    h.part_entry_lba = u64::from_le_bytes([sector1[72],sector1[73],sector1[74],sector1[75],sector1[76],sector1[77],sector1[78],sector1[79]]);
    h.num_part_entries = u32::from_le_bytes([sector1[80],sector1[81],sector1[82],sector1[83]]);
    h.part_entry_size = u32::from_le_bytes([sector1[84],sector1[85],sector1[86],sector1[87]]);
    Some(h)
}
