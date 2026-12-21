// Rust translation of include/ini.h (oZone GUI, trunk r248)
pub type l_text = *const u8;
pub type l_char = i8;
pub type l_int = i32;
pub type l_color = i32;
pub type l_bool = i32;

pub fn INISectionExists(szFileName: l_text, szSection: l_text) -> l_bool { false }
pub fn RegistryGetKey(path: l_text, key: l_text) -> l_char { todo!() }
pub fn RegistryGetInteger(path: l_text, key: l_text) -> l_int { 0 }
pub fn RegistryGetColor(name: l_char) -> l_color { 0 }
pub fn INIGet(file: l_text, path: l_text, key: l_text) -> l_char { todo!() }
pub fn INIGetInteger(szFileName: l_text, szSection: l_text, szItem: l_text, iDefault: l_int) -> l_int { iDefault }
pub fn INIGetText(szFileName: l_text, szSection: l_text, szItem: l_text, szValue: l_text, szDefault: l_text) {}
pub fn INIGetNew(szFileName: l_text, szSection: l_text, szItem: l_text, szDefault: l_text) -> l_text { todo!() }
pub fn INIGetColor(szFileName: l_text, szSection: l_text, szItem: l_text, colDefault: l_color) -> l_color { colDefault }
