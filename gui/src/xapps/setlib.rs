// Rust translation of src/xapps/setlib.c (oZone GUI, trunk r248)
pub type l_ulong = u32;
pub type l_text = *const u8;
pub type l_int = i32;
pub type l_bool = i32;
pub type p_bitmap = *mut ();
pub type PWidget = *mut TWidget;
pub type PEvent = *mut ();
pub type PListview = *mut ();

pub const AppVersion: l_ulong = ULONG_ID(0, 0, 0, 1);
pub static AppName: [l_char; 6] = *b"setlib";

pub static mut SetLibClass: PWidgetClass = todo!();

pub struct TWidget;
pub struct TRect { pub a: TPoint_, pub b: TPoint_ }
pub struct TPoint_ { pub x: l_int, pub y: l_int }

pub fn DynLdLibraryGetUid(File: l_text, Id: *mut l_uid) -> l_bool { false }
pub fn RegenerateKeys(l: PListview, key: l_text) {}
pub fn GenerateItems(l: PListview, Stuff: l_text) {}
pub fn AppEventHandler(o: PWidget, Ev: PEvent) -> l_bool { false }
pub fn Main(argc: l_int, argv: *mut l_text) -> l_int { 0 }
pub fn Close() {}