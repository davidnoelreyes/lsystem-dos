// Rust translation of include/memfile.h (oZone GUI, trunk r248)
pub type PFile = *mut ();
pub type PBinData = *mut TBinData;

pub struct TBinData { pub Data: *mut (), pub Size: l_ulong }
pub fn MemFileNewEmpty() -> PFile { todo!() }
pub fn FileExtractToBinData(f: PFile) -> PBinData { todo!() }
pub fn MemFileFromBinData(b: PBinData) -> PFile { todo!() }
pub fn MemFileFromFreeBinData(b: PBinData) -> PFile { todo!() }
pub fn MemFileCloseToBinData(f: PFile) -> PBinData { todo!() }
