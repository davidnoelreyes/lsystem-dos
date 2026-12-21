// Rust translation of src/xapps/xsystem.c (oZone GUI, trunk r248)
pub type l_ulong = u32;
pub type l_text = *const u8;
pub type l_int = i32;
pub type l_bool = i32;
pub type p_bitmap = *mut ();
pub type PWidget = *mut TWidget;
pub type PEvent = *mut ();
pub type PTreeItem = *mut ();

pub const AppVersion: l_ulong = ULONG_ID(0, 0, 0, 0);
pub static AppName: [l_char; 7] = *b"xsystem";

pub static mut XSystemClass: PWidgetClass = todo!();

pub struct TWidget;
pub struct TRect { pub a: TPoint_, pub b: TPoint_ }
pub struct TPoint_ { pub x: l_int, pub y: l_int }

pub fn AddTreeAppItem(o: PTreeItem, Caption: l_text, Key: l_text, Icon: p_bitmap, GenerateSubs: Option<fn(PTreeItem)>, App: PApplication) -> PTreeItem { todo!() }
pub fn GenerateProcessList(o: PTreeItem) {}
pub fn AppEventHandler(o: PWidget, Event: PEvent) -> l_bool { false }
pub fn Main(argc: l_int, argv: *mut l_text) -> l_int { 0 }
pub fn Close() {}