// Rust translation of src/registry.c (oZone GUI, trunk r248)
pub type l_long = i64;
pub type l_short = i16;
pub type l_int = i32;
pub type l_ubig = u64;
pub type l_char = i8;
pub type l_text = *const u8;
pub type l_bool = i32;
pub type l_uchar = u8;
pub type PRegKey = *mut TRegKey;
pub type PFile = *mut ();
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

pub fn FreeKey(o: PRegKey) {}
pub fn LoadRegistry() -> l_bool { false }
pub fn GenerateTmpId(o: PRegKey, Id: l_ulong) {}
pub fn WriteKey(f: PFile, o: PRegKey) {}
pub fn SaveRegistry() {}
pub fn ResolveKeyEx(Name: l_text, o: PRegKey) -> PRegKey { todo!() }
pub fn ResolveKey(Name: l_text) -> PRegKey { todo!() }
pub fn KeyExists(Name: l_text) -> l_bool { false }
pub fn DeleteKeyEx(o: PRegKey) {}
pub fn DeleteKey(Name: l_text) {}
pub fn NewKeyEx(p: PRegKey, Name: l_text) -> PRegKey { todo!() }
pub fn NewKey(Parent: l_text, Name: l_text) -> l_uchar { 0 }
pub fn GetOrCreateKeyEx(o: PRegKey, Name: l_text) -> PRegKey { todo!() }
pub fn GetOrCreateKey(key: l_text) -> PRegKey { todo!() }
pub fn CreateKey(key: l_text) {}
pub fn RenameKey(Key: l_text, NewName: l_text) -> l_uchar { 0 }
pub fn _GetKeyName(o: PRegKey) -> l_text { todo!() }
pub fn GetParentKeyName(Key: l_text) -> l_text { todo!() }
pub fn KeySetData(Name: l_text, Type: l_uchar, Data: *mut ()) -> l_bool { false }
pub fn KeyGetData(Name: l_text, Type: l_uchar, Def: *mut ()) -> *mut () { todo!() }
pub fn KeySetText(Name: l_text, Val: l_text) -> l_bool { false }
pub fn KeySetNothing(Name: l_text) {}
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
pub fn GetColorFromHex(Code: l_text) -> l_int { 0 }
pub fn RegistryRunEntries(Name: l_text) {}
pub fn RegistryReLoad() {}
pub fn RegistrySave() {}
pub fn NRegistryInit() {}
pub fn NRegistryUnInit() {}
