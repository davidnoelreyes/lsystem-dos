//! Extensiones FAT32/LFN (aislado, sin romper fs/fat.rs existente).

#[repr(C, packed)]
#[derive(Clone, Copy, Default)]
pub struct BpbFat32 {
    pub jmp: [u8;3],
    pub oem: [u8;8],
    pub bytes_per_sector: u16,
    pub sectors_per_cluster: u8,
    pub reserved_sectors: u16,
    pub fats: u8,
    pub root_entries: u16,
    pub total_sectors16: u16,
    pub media: u8,
    pub fat_size16: u16,
    pub sectors_per_track: u16,
    pub heads: u16,
    pub hidden_sectors: u32,
    pub total_sectors32: u32,
    pub fat_size32: u32,
    pub ext_flags: u16,
    pub fs_version: u16,
    pub root_cluster: u32,
    pub fs_info: u16,
    pub backup_boot: u16,
}

pub fn parse_bpb(sector:&[u8]) -> Option<BpbFat32> {
    if sector.len() < 90 { return None; }
    let mut b=BpbFat32::default();
    b.jmp.copy_from_slice(&sector[0..3]);
    b.oem.copy_from_slice(&sector[3..11]);
    b.bytes_per_sector=u16::from_le_bytes([sector[11],sector[12]]);
    b.sectors_per_cluster=sector[13];
    b.reserved_sectors=u16::from_le_bytes([sector[14],sector[15]]);
    b.fats=sector[16];
    b.root_entries=u16::from_le_bytes([sector[17],sector[18]]);
    b.total_sectors16=u16::from_le_bytes([sector[19],sector[20]]);
    b.media=sector[21];
    b.fat_size16=u16::from_le_bytes([sector[22],sector[23]]);
    b.sectors_per_track=u16::from_le_bytes([sector[24],sector[25]]);
    b.heads=u16::from_le_bytes([sector[26],sector[27]]);
    b.hidden_sectors=u32::from_le_bytes([sector[28],sector[29],sector[30],sector[31]]);
    b.total_sectors32=u32::from_le_bytes([sector[32],sector[33],sector[34],sector[35]]);
    b.fat_size32=u32::from_le_bytes([sector[36],sector[37],sector[38],sector[39]]);
    b.ext_flags=u16::from_le_bytes([sector[40],sector[41]]);
    b.fs_version=u16::from_le_bytes([sector[42],sector[43]]);
    b.root_cluster=u32::from_le_bytes([sector[44],sector[45],sector[46],sector[47]]);
    b.fs_info=u16::from_le_bytes([sector[48],sector[49]]);
    b.backup_boot=u16::from_le_bytes([sector[50],sector[51]]);
    Some(b)
}

#[derive(Clone,Copy)]
pub struct LfnEntry {
    pub order: u8,
    pub chars: [u16; 13],
    pub attr: u8,
    pub checksum: u8,
}

pub fn parse_lfn(entry:&[u8]) -> Option<LfnEntry> {
    if entry.len() < 32 { return None; }
    if entry[11] != 0x0F { return None; }
    let mut chars=[0u16;13];
    let mut idx=0;
    for off in [1usize,3,5,7,9].iter() { chars[idx]=u16::from_le_bytes([entry[*off],entry[*off+1]]); idx+=1; }
    for off in [14usize,16,18,20,22,24].iter() { chars[idx]=u16::from_le_bytes([entry[*off],entry[*off+1]]); idx+=1; }
    for off in [28usize,30].iter() { chars[idx]=u16::from_le_bytes([entry[*off],entry[*off+1]]); idx+=1; }
    Some(LfnEntry { order: entry[0], chars, attr: entry[11], checksum: entry[13] })
}

pub fn lfn_checksum(short_name:&[u8;11]) -> u8 {
    let mut sum: u8 = 0;
    for &b in short_name.iter() {
        sum = ((sum & 1) << 7).wrapping_add(sum >> 1).wrapping_add(b);
    }
    sum
}
