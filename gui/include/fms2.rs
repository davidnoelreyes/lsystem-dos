// Rust translation of include/fms2.h (oZone GUI, trunk r248)
pub type l_text = *const u8;
pub type l_ulong = u32;
pub type l_bool = i32;
pub type PList = *mut ();
pub type PFileInfo = *mut ();
pub type PIcon = *mut ();
pub type PMenu = *mut ();
pub type p_bitmap = *mut ();

pub struct TDataTypeEx {
    pub TypeId: l_ulong,
    pub TypeName: l_text,
    pub Default: PIcon,
    pub GetIcons: Option<fn(PFileInfo) -> PIcon>,
    pub Actions: PList,
    pub Flags: l_ulong,
}
pub struct TDTAction {
    pub ActionMsg: l_ulong,
    pub Name: l_text,
    pub Runner: l_text,
    pub Run: Option<fn(PFileInfo, i32, l_text, PApplication, PErrorHandler) -> l_bool>,
    pub FavoriteWeight: l_ulong,
}

pub const DTEF_FREEICONS: l_ulong = 0x01;
pub const DTEF_STRICTINTERNAL: l_ulong = 0x02;
pub fn FileHandleMsg(f: PFileInfo, Msg: l_ulong) -> l_bool { false }
pub fn FileGetMenu2(f: PFileInfo, Flags: l_ulong) -> PMenu { todo!() }
pub fn FileGetIcon2(f: PFileInfo, Size: l_ulong, ToFree: l_ulong) -> p_bitmap { todo!() }
pub fn FileGetIcons2(f: PFileInfo, i16: l_ulong, i32: l_ulong, i48: l_ulong, fi: l_ulong) {}
pub fn RunFile2(f: PFileInfo, argc: i32, argv: l_text) -> l_bool { false }
pub fn AddDTAction(dte: PDataTypeEx, Name: l_text, Runner: l_text, Run: Option<fn(PFileInfo, i32, l_text, PApplication, PErrorHandler) -> l_bool>, FavoriteWeight: l_ulong) -> PDTAction { todo!() }
pub fn AddDataTypeEx(TypeId: l_ulong, TypeName: l_text, Icon16: p_bitmap, Icon32: p_bitmap, Icon48: p_bitmap, GetIcons: Option<fn(PFileInfo) -> PIcon>, Flags: l_ulong) -> PDataTypeEx { todo!() }
pub fn _GetDataTypeEx(TypeId: l_ulong) -> PDataTypeEx { todo!() }
pub fn GetTypeDefaultMsg(TypeId: l_ulong) -> l_ulong { 0 }
pub fn ExecutePDAction(a: PDTAction, f: PFileInfo, argc: i32, argv: l_text) -> l_bool { false }
pub fn FileGetIconsEx(f: PFileInfo) -> PIcon { todo!() }
pub fn FileRun(file: l_text, Args: l_text) -> l_bool { false }
pub fn ExecutePDAction2(a: PDTAction, f: PFileInfo, argc: i32, argv: l_text, Host: PApplication, h: PErrorHandler) -> l_bool { false }
pub fn RunFile3(f: PFileInfo, argc: i32, argv: l_text, Host: PApplication, h: PErrorHandler) -> l_bool { false }
pub fn FileHandleMsg2(f: PFileInfo, Msg: l_ulong, h: PErrorHandler) -> l_bool { false }
