// Rust translation of include/debug.h (oZone GUI, trunk r248)
pub type l_text = *const u8;
pub type l_bool = i32;

pub fn DebugMessage(format: l_text, ...) {}
pub fn DebugWarning(format: l_text, ...) {}
pub fn DebugError(format: l_text, ...) {}
pub fn DebugFatal(format: l_text, ...) {}
pub fn GSSystemDebugInstall(szFilename: l_text) {}
pub fn GSSystemDebugUninstall() {}
pub fn DebugCheckPtr(inf: l_text, ptr: *mut ()) -> l_bool { false }
pub fn DCkPt(i: l_text, p: *mut ()) -> bool { DebugCheckPtr(i, p) }
