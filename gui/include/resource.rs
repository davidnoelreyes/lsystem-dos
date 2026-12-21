// Rust translation of include/resource.h (oZone GUI, trunk r248)
pub type l_char = i8;
pub type l_ulong = u32;
pub type l_text = *const u8;
pub type PList = *mut ();
pub type PFile = *mut ();
pub type PFileInfo = *mut ();
pub type PIcon = *mut ();

pub const RESLNKVERSION: l_ulong = ULONG_ID(0, 0, 0, 1);

pub struct TResEntry {
    pub Name: [l_char; 32],
    pub DataType: l_ulong,
    pub DataEncode: l_ulong,
    pub DataSize: l_ulong,
}
pub struct TResHead {
    pub Magic: l_ulong,
    pub FormatVersion: l_ulong,
    pub Entries: l_ulong,
}

pub fn LoadRessourceFile(File: l_text) -> PList { todo!() }
pub fn SaveRessourceFile(File: l_text, Data: PList) -> l_bool { false }
pub fn DMSWriteRessource(f: PFile, Lst: PList, Entries: &mut l_ulong) {}
pub fn DMSLoadRessource(f: PFile, Entries: l_ulong) -> PList { todo!() }
pub fn GetDynLdIcon(f: PFileInfo) -> PIcon { todo!() }
pub fn GetDynLdIconEx(File: l_text) -> PIcon { todo!() }
