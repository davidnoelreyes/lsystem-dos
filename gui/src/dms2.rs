// Rust translation of src/dms2.c (oZone GUI, trunk r248)
// Sub-codec and data type management
pub type l_int = i32;
pub type l_ulong = u32;
pub type l_text = *const u8;
pub type l_bool = i32;
pub type p_bitmap = *mut ();
pub type PCodec = *mut TCodec;
pub type PSubCodec = *mut TSubCodec;
pub type PDataTypeMan = *mut TDataTypeMan;
pub type PFExt = *mut TFExt;
pub type PMimeDat = *mut TMimeDat;

pub struct TCodec {
    pub Name: l_text,
    pub ID: l_ulong,
}

pub struct TSubCodec {
    pub Name: l_text,
    pub TypeId: l_ulong,
}

pub struct TFExt {
    pub Ext: l_text,
    pub CodecId: l_ulong,
}

pub struct TMimeDat {
    pub Mime: l_text,
    pub CodecId: l_ulong,
}

pub struct TDataTypeMan {
    pub TypeId: l_ulong,
}

pub fn _GetSubCodec(o: PCodec, TypeId: l_ulong) -> PSubCodec { todo!() }
pub fn InitGenericSubCodecs() {}
pub fn FreeFExt(o: PFExt) {}
pub fn FreeMimeDat(o: PMimeDat) {}
pub fn FreeCodec2(o: PCodec) {}
pub fn FreeSubCodec(o: PSubCodec) {}
pub fn AddFileExtention(FExt: l_text, CodecId: l_ulong) {}
pub fn AddMimeType(Mime: l_text, CodecId: l_ulong) {}
pub fn _GetDataTypeMan(TypeId: l_ulong) -> PDataTypeMan { todo!() }
pub fn GetDataTypeMan(TypeId: l_ulong) -> PDataTypeMan { todo!() }
pub fn RegisterDataType(TypeId: l_ulong, Free: Option<fn(*mut ())>, Duplicate: Option<fn(*mut ())>) -> PDataTypeMan { todo!() }
pub fn AddCodec(Name: l_text, CodecId: l_ulong, Icon16: p_bitmap, Icon32: p_bitmap, Icon48: p_bitmap, GetIcons: Option<fn(PFileInfo) -> p_bitmap>, DefaultExtention: l_text, DefaultMimeType: l_text, FavoriteType: l_ulong, Flags: l_ulong) -> PCodec { todo!() }
pub fn GetCodec(CodecId: l_ulong) -> PCodec { todo!() }
pub fn GetCodecFileExtention(FExt: l_text) -> PCodec { todo!() }
pub fn GetCodecMimeType(Mime: l_text) -> PCodec { todo!() }
pub fn GetCodecFileInfo(f: PFileInfo) -> PCodec { todo!() }
pub fn AddSubCodec(Codec: PCodec, o: PSubCodec) {}
pub fn SetDefaultSubCodec(TypeId: l_ulong, sc: PSubCodec) {}
pub fn GetSubCodec(CodecId: l_ulong, TypeId: l_ulong) -> PSubCodec { todo!() }
pub fn GetSubCodecFileExtention(FExt: l_text, TypeId: l_ulong) -> PSubCodec { todo!() }
pub fn GetSubCodecMimeType(Mime: l_text, TypeId: l_ulong) -> PSubCodec { todo!() }
pub fn GetSubCodecFile(File: l_text, TypeId: l_ulong) -> PSubCodec { todo!() }
pub fn GetDefaultSubCodec(TypeId: l_ulong) -> PSubCodec { todo!() }
pub fn SubCodecSaveEmu(o: PSubCodec, File: l_text, Data: *mut (), ExtraSave: *mut l_ulong, h: *mut ()) -> l_bool { false }
pub fn SaveDataEx(File: l_text, Data: *mut (), TypeId: l_ulong, CodecId: l_ulong, ExtraSave: *mut l_ulong, h: *mut ()) -> l_bool { false }
pub fn SaveData2(File: l_text, Data: *mut (), TypeId: l_ulong) -> l_bool { false }
pub fn SubCodecLoadEmu(o: PSubCodec, File: l_text, Data: *mut (), ExtraLoad: *mut l_ulong, h: *mut ()) -> l_bool { false }
pub fn LoadDataEx(File: l_text, TypeId: l_ulong, CodecId: l_ulong, ExtraLoad: *mut l_ulong, h: *mut ()) -> *mut () { todo!() }
pub fn LoadDataFromRessource(TypeId: l_ulong, File: l_text, Item: l_text) -> *mut () { todo!() }