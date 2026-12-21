// Rust translation of src/xlib/memfile.c (oZone GUI, trunk r248)
pub type l_long = i32;
pub type l_int = i32;
pub type l_char = i8;
pub type l_ulong = u32;
pub type l_bool = i32;
pub type l_text = *const u8;
pub type p_bitmap = *mut ();
pub type PFile = *mut ();
pub type PBinData = *mut TBinData;

pub struct TBinData { pub Data: *mut (), pub Size: l_ulong }

pub const AppVersion: l_ulong = ULONG_ID(0, 0, 0, 1);
pub static AppName: [l_char; 15] = *b"Mem File";
pub static nUID: [u8; 13] = *b"memfile";
pub static NeededLibs: [*const l_text; 1] = [b"\0".as_ptr() as *const l_text];

pub fn MemFileNewEmpty() -> PFile { todo!() }
pub fn FileExtractToBinData(f: PFile) -> PBinData { todo!() }
pub fn MemFileFromBinData(b: PBinData) -> PFile { todo!() }
pub fn MemFileFromFreeBinData(b: PBinData) -> PFile { todo!() }
pub fn MemFileCloseToBinData(f: PFile) -> PBinData { todo!() }
pub fn LibMain(argc: l_int, argv: l_text) -> l_bool { true }
pub fn Close() {}
