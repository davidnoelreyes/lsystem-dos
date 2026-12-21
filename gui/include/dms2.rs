// Rust translation of include/dms2.h (oZone GUI, trunk r248)
pub type l_text = *const u8;
pub type l_ulong = u32;
pub type l_bool = i32;
pub type l_ptr = *mut ();
pub type PList = *mut ();
pub type PFile = *mut ();
pub type PFileInfo = *mut ();
pub type PIcon = *mut ();
pub type PErrorHandler = *mut ();
pub type p_bitmap = *mut ();
pub type PBinData = *mut TBinData;

pub struct TBinData { pub Data: *mut (), pub Size: l_ulong }

pub struct TFExt { pub CodecId: l_ulong }
pub type PFExt = *mut TFExt;
pub struct TMimeDat { pub CodecId: l_ulong }
pub type PMimeDat = *mut TMimeDat;
pub struct TCodec {
    pub Name: l_text,
    pub CodecId: l_ulong,
    pub SubCodecs: PList,
    pub Default: PIcon,
    pub GetIcons: Option<fn(PFileInfo) -> PIcon>,
    pub DefaultExtention: l_text,
    pub DefaultMimeType: l_text,
    pub FavoriteType: l_ulong,
    pub Flags: l_ulong,
}
pub struct TSubCodec {
    pub TypeId: l_ulong,
    pub CodecId: l_ulong,
    pub Flags: l_ulong,
    pub SaveToFile: Option<fn(l_text, l_ptr, l_ulong, PErrorHandler) -> l_bool>,
    pub LoadFromFile: Option<fn(l_text, l_ptr, l_ulong, PErrorHandler) -> l_bool>,
    pub Save: Option<fn(PFile, l_ptr, l_ulong, l_ulong, PErrorHandler) -> l_bool>,
    pub Load: Option<fn(PFile, l_ptr, l_ulong, l_ulong, PErrorHandler) -> l_bool>,
    pub DefaultExtraSave: *mut l_ulong,
    pub DefaultExtraLoad: *mut l_ulong,
    pub ExtraSaveSetApp: l_text,
    pub ExtraLoadSetApp: l_text,
}
pub struct TDataTypeMan {
    pub TypeId: l_ulong,
    pub Free: Option<fn(*mut ())>,
    pub Duplicate: Option<fn(*mut ()) -> *mut ()>,
    pub DefaultSubcodec: PSubCodec,
}

pub fn FEXT(o: *mut TFExt) -> *mut TFExt { o }
pub fn MIMEDAT(o: *mut TMimeDat) -> *mut TMimeDat { o }
pub const CDCF_FREEICONS: l_ulong = 0x01;
pub fn DMS2Init() {}
pub fn DMS2DeInit() {}
pub fn GetDataTypeMan(TypeId: l_ulong) -> PDataTypeMan { todo!() }
pub fn AddMimeType(Mime: l_text, CodecId: l_ulong) {}
pub fn AddFileExtention(FExt: l_text, CodecId: l_ulong) {}
pub fn RegisterDataType(TypeId: l_ulong, Free: Option<fn(*mut ())>, Duplicate: Option<fn(*mut ()) -> *mut ()>) -> PDataTypeMan { todo!() }
pub fn AddCodec(Name: l_text, CodecId: l_ulong, Icon16: p_bitmap, Icon32: p_bitmap, Icon48: p_bitmap, GetIcons: Option<fn(PFileInfo) -> PIcon>, DefaultExtention: l_text, DefaultMimeType: l_text, FavoriteType: l_ulong, Flags: l_ulong) -> PCodec { todo!() }
pub fn GetCodec(CodecId: l_ulong) -> PCodec { todo!() }
pub fn GetCodecFileExtention(FExt: l_text) -> PCodec { todo!() }
pub fn AddNewSubCodec(Codec: PCodec, TypeId: l_ulong, Flags: l_ulong, SaveToFile: Option<fn(l_text, l_ptr, l_ulong, PErrorHandler) -> l_bool>, LoadFromFile: Option<fn(l_text, l_ptr, l_ulong, PErrorHandler) -> l_bool>, Save: Option<fn(PFile, l_ptr, l_ulong, l_ulong, PErrorHandler) -> l_bool>, Load: Option<fn(PFile, l_ptr, l_ulong, l_ulong, PErrorHandler) -> l_bool>, DefaultExtraSave: *mut l_ulong, DefaultExtraLoad: *mut l_ulong, ExtraSaveSetApp: l_text, ExtraLoadSetApp: l_text) -> PSubCodec { todo!() }
pub fn NewSubCodec(TypeId: l_ulong, CodecId: l_ulong, Flags: l_ulong, SaveToFile: Option<fn(l_text, l_ptr, l_ulong, PErrorHandler) -> l_bool>, LoadFromFile: Option<fn(l_text, l_ptr, l_ulong, PErrorHandler) -> l_bool>, Save: Option<fn(PFile, l_ptr, l_ulong, l_ulong, PErrorHandler) -> l_bool>, Load: Option<fn(PFile, l_ptr, l_ulong, l_ulong, PErrorHandler) -> l_bool>, DefaultExtraSave: *mut l_ulong, DefaultExtraLoad: *mut l_ulong, ExtraSaveSetApp: l_text, ExtraLoadSetApp: l_text) -> PSubCodec { todo!() }
pub fn AddSubCodec(Codec: PCodec, o: PSubCodec) {}
pub fn SetDefaultSubCodec(TypeId: l_ulong, sc: PSubCodec) {}
pub fn GetSubCodec(CodecId: l_ulong, TypeId: l_ulong) -> PSubCodec { todo!() }
pub fn GetSubCodecFileExtention(FExt: l_text, TypeId: l_ulong) -> PSubCodec { todo!() }
pub fn GetSubCodecMimeType(Mime: l_text, TypeId: l_ulong) -> PSubCodec { todo!() }
pub fn GetFileExtention(File: l_text) -> l_text { todo!() }
pub fn SaveDataEx(File: l_text, Data: *mut (), TypeId: l_ulong, CodecId: l_ulong, ExtraSave: l_ulong, h: PErrorHandler) -> l_bool { false }
pub fn SaveData2(File: l_text, Data: *mut (), TypeId: l_ulong) -> l_bool { false }
pub fn LoadDataEx(File: l_text, TypeId: l_ulong, CodecId: l_ulong, ExtraLoad: l_ulong, h: PErrorHandler) -> *mut () { todo!() }
pub fn LoadData2(File: l_text, TypeId: l_ulong) -> *mut () { todo!() }
pub fn NewBinData(Data: *mut (), Size: l_ulong) -> PBinData { todo!() }
pub fn DuplicateData2(TypeId: l_ulong, Data: *mut ()) -> *mut () { todo!() }
pub fn FreeData2(TypeId: l_ulong, Data: *mut ()) {}
pub fn GetDefaultSubCodec(TypeId: l_ulong) -> PSubCodec { todo!() }
pub fn GetCodecFileInfo(f: PFileInfo) -> PCodec { todo!() }
pub fn DMS2InstallIcons() {}
pub fn NewIcon(i16: p_bitmap, i32: p_bitmap, i48: p_bitmap) -> PIcon { todo!() }
pub fn FreeIcon(i: PIcon) {}
pub fn NewIcon2(i16: p_bitmap, i32: p_bitmap, i48: p_bitmap) -> PIcon { todo!() }
pub fn DuplicateIcon(i: PIcon) -> PIcon { todo!() }
pub fn DuplicateFileRef(Data: *mut ()) -> *mut () { todo!() }
pub fn FreeBinData(o: *mut ()) {}
