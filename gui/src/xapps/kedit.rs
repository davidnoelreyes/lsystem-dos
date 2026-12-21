// Rust translation of src/xapps/kedit.c (oZone GUI, trunk r248)
pub type l_ulong = u32;
pub type l_text = *const u8;
pub type l_int = i32;
pub type l_bool = i32;
pub type p_bitmap = *mut ();
pub type PWidget = *mut TWidget;
pub type PEvent = *mut ();

pub const AppVersion: l_ulong = ULONG_ID(0, 0, 0, 1);
pub static AppName: [l_char; 5] = *b"kedit";

pub static mut KeybEdClass: PWidgetClass = todo!();

pub struct TWidget;
pub struct TRect { pub a: TPoint_, pub b: TPoint_ }
pub struct TPoint_ { pub x: l_int, pub y: l_int }

pub fn KeybEdEventHandler(o: PWidget, Event: PEvent) -> l_bool { false }
pub fn KeybEdDraw(o: PWidget, buffer: p_bitmap, rect: PRect) {}
pub fn NewKeybEdit(r: TRect, Table: *mut l_short) -> *mut () { todo!() }
pub fn read_key_table(dest: *mut u16, src: *mut u16, section: l_text) {}
pub fn WriteCfgSection(f: *mut (), Sec: *mut l_short, Sys: *mut l_short, Name: l_text) {}
pub fn AppEventHandler(o: PWidget, Event: PEvent) -> l_bool { false }
pub fn Main(argc: l_int, argv: *mut l_text) -> l_int { 0 }
pub fn Close() {}