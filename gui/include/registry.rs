// Rust translation of include/registry.h (oZone GUI, trunk r248)
pub type l_text = *const u8;
pub type l_uchar = u8;
pub type l_long = i64;
pub type l_short = i16;
pub type l_int = i32;
pub type l_bool = i32;
pub type l_ubig = u64;
pub type PRegKey = *mut TRegKey;

pub const NREGISTRY_MAGIC: l_ulong = LONG_ID('P', 'h', 'R', 'g');
pub const RKT_NODATA: l_uchar = 0x00;
pub const RKT_CHAR: l_uchar = 0x01;
pub const RKT_BOOL: l_uchar = 0x02;
pub const RKT_SHORT: l_uchar = 0x03;
pub const RKT_INT: l_uchar = 0x04;
pub const RKT_LONG: l_uchar = 0x04;
pub const RKT_BIG: l_uchar = 0x05;
pub const RKT_FLOAT: l_uchar = 0x06;
pub const RKT_DOUBLE: l_uchar = 0x07;
pub const RKT_RECT: l_uchar = 0x08;
pub const RKT_POINT: l_uchar = 0x09;
pub const RKT_TEXT: l_uchar = 0x0A;
pub const RKT_LINK: l_uchar = 0x0B;

pub struct TRegKey {
    pub Name: l_text,
    pub Type: l_uchar,
    pub Data: *mut (),
    pub Parent: PRegKey,
    pub Last: PRegKey,
    pub Next: PRegKey,
    pub Prev: PRegKey,
    pub TmpId: l_ulong,
    pub __e: l_uchar,
}
pub struct TRegHead {
    pub Magic: l_ulong,
    pub Keys: l_ulong,
}

pub fn NRegistryInit() {}
pub fn NRegistryUnInit() {}
pub fn RegistryReLoad() {}
pub fn RegistrySave() {}
pub fn ResolveKey(Name: l_text) -> PRegKey { todo!() }
pub fn KeyExists(Name: l_text) -> l_bool { false }
pub fn NewKey(Parent: l_text, Name: l_text) -> l_uchar { 0 }
pub fn DeleteKey(Name: l_text) {}
pub fn DeleteKeyEx(o: PRegKey) {}
pub fn KeySetText(Name: l_text, Val: l_text) -> l_bool { false }
pub fn KeyGetText(Name: l_text, Def: l_text) -> l_text { todo!() }
pub fn KeySetLong(Name: l_text, Val: l_long) -> l_bool { false }
pub fn KeyGetLong(Name: l_text, Def: l_long) -> l_long { Def }
pub fn KeySetChar(Name: l_text, Val: l_char) -> l_bool { false }
pub fn KeyGetChar(Name: l_text, Def: l_char) -> l_char { Def }
pub fn KeySetBool(Name: l_text, Val: l_bool) -> l_bool { false }
pub fn KeyGetBool(Name: l_text, Def: l_bool) -> l_bool { Def }
pub fn KeySetShort(Name: l_text, Val: l_short) -> l_bool { false }
pub fn KeyGetShort(Name: l_text, Def: l_short) -> l_short { Def }
pub fn KeySetInt(Name: l_text, Val: l_int) -> l_bool { false }
pub fn KeyGetInt(Name: l_text, Def: l_int) -> l_int { Def }
pub fn KeySetBig(Name: l_text, Val: l_ubig) -> l_bool { false }
pub fn KeyGetBig(Name: l_text, Def: l_ubig) -> l_ubig { Def }
pub fn KeySetNothing(Name: l_text) {}
pub fn GetParentKeyName(Key: l_text) -> l_text { todo!() }
pub fn RenameKey(Key: l_text, NewName: l_text) -> l_uchar { 0 }
pub fn RegistryRunEntries(Name: l_text) {}
pub fn CreateKey(key: l_text) {}
pub fn GetOrCreateKey(key: l_text) -> PRegKey { todo!() }
pub fn GetColorFromHex(Code: l_text) -> l_int { 0 }
