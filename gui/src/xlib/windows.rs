// Rust translation of src/xlib/windows.c (oZone GUI, trunk r248)
// Note: identified as essentially duplicate of window.c in earlier work
pub type l_ulong = u32;
pub type l_text = *const u8;
pub type l_int = i32;
pub type l_bool = i32;
pub type p_bitmap = *mut ();
pub type PWidget = *mut TWidget;
pub type PEvent = *mut ();

pub const AppVersion: l_ulong = ULONG_ID(0, 0, 0, 1);
pub static AppName: [l_char; 7] = *b"windows";

pub static mut WindowsClass: PWidgetClass = todo!();

pub struct TWidget;
pub struct TRect { pub a: TPoint_, pub b: TPoint_ }
pub struct TPoint_ { pub x: l_int, pub y: l_int }

pub fn AppEventHandler(o: PWidget, Ev: PEvent) -> l_bool { false }
pub fn Main() -> l_int { 0 }
pub fn Close() {}
