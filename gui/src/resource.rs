// Rust translation of src/resource.c (oZone GUI, trunk r248)
// (src/recource.c contiene el mismo código; se traduce una sola vez)
pub type l_long = i32;
pub type l_int = i32;
pub type l_ulong = u32;
pub type l_bool = i32;
pub type l_text = *const u8;
pub type PList = *mut ();
pub type PFile = *mut ();
pub type PFileInfo = *mut ();
pub type PIcon = *mut ();

pub fn DMSLoadRessource(f: PFile, Entrys: l_ulong) -> PList { todo!() }
pub fn DMSLoadSpecificRessource(f: PFile, Entrys: l_ulong, Name: l_text, Type: l_ulong) -> *mut () { todo!() }
pub fn DMSWriteRessource(f: PFile, Lst: PList, Entrys: &mut l_ulong) {}
pub fn SaveRessourceFile(File: l_text, Data: PList) -> l_bool { false }
pub fn LoadRessourceFile(File: l_text) -> PList { todo!() }
pub fn GetDynLdIconEx(File: l_text) -> PIcon { todo!() }
pub fn GetDynLdIcon(f: PFileInfo) -> PIcon { todo!() }
