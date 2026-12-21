// Rust translation of src/xapps/openwth.c (oZone GUI, trunk r248)
pub type l_ulong = u32;
pub type l_text = *const u8;
pub type l_int = i32;
pub type l_bool = i32;
pub type p_bitmap = *mut ();
pub type PWidget = *mut TWidget;
pub type PEvent = *mut ();
pub type PTreeItem = *mut ();

pub const AppVersion: l_ulong = ULONG_ID(0, 0, 1, 0);
pub static AppName: [l_char; 8] = *b"openwth";

pub static mut OpenWTHClass: PWidgetClass = todo!();

pub struct TWidget;
pub struct TRect { pub a: TPoint_, pub b: TPoint_ }
pub struct TPoint_ { pub x: l_int, pub y: l_int }

pub fn AppEventHandler(o: PWidget, Event: PEvent) -> l_bool { false }
pub fn AddTreeActionItem(o: PTreeItem, Caption: l_text, Key: l_text, Icon: p_bitmap, GenerateSubs: Option<fn(PTreeItem)>, Act: *mut ()) -> PTreeItem { todo!() }
pub fn MakeDTEItems(i: PTreeItem, dte: *mut ()) {}
pub fn Main(argc: l_int, argv: *mut l_text) -> l_int { 0 }
pub fn Close() {}