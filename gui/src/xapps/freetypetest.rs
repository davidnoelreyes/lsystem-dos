// Rust translation of src/xapps/freetypetest.c (oZone GUI, trunk r248)
// Note: depends on freetype external library, but we translate the skeleton
pub type l_ulong = u32;
pub type l_text = *const u8;
pub type l_int = i32;
pub type l_bool = i32;
pub type p_bitmap = *mut ();
pub type PWidget = *mut TWidget;
pub type PEvent = *mut ();

pub const AppVersion: l_ulong = ULONG_ID(0, 1, 0, 0);
pub static AppName: [l_char; 13] = *b"freetypetest";

pub static mut FreeTypeTestClass: PWidgetClass = todo!();

pub struct TWidget;
pub struct TRect { pub a: TPoint_, pub b: TPoint_ }
pub struct TPoint_ { pub x: l_int, pub y: l_int }

pub fn TimerPoll(arg: *mut ()) {}
pub fn my_draw_bitmap(FTBmp: *mut (), Out: p_bitmap, dx: l_int, dy: l_int) {}
pub fn STDDraw(o: PWidget, buffer: p_bitmap, w: PRect) {}
pub fn FTDraw(o: PWidget, buffer: p_bitmap, w: PRect) {}
pub fn AppEventHandler(o: PWidget, Ev: PEvent) -> l_bool { false }
pub fn Main(argc: l_int, argv: *mut l_text) -> l_int { 0 }
pub fn Close() {}