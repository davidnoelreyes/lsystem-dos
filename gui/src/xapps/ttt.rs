// Rust translation of src/xapps/ttt.c (oZone GUI, trunk r248)
pub type l_ulong = u32;
pub type l_text = *const u8;
pub type l_int = i32;
pub type l_bool = i32;
pub type p_bitmap = *mut ();
pub type PWidget = *mut TWidget;
pub type PEvent = *mut ();

pub const AppVersion: l_ulong = ULONG_ID(0, 0, 1, 0);
pub static AppName: [l_char; 4] = *b"ttt";

pub static mut TTTClass: PWidgetClass = todo!();

pub struct TWidget;
pub struct TRect { pub a: TPoint_, pub b: TPoint_ }
pub struct TPoint_ { pub x: l_int, pub y: l_int }

pub fn SurfaceDraw(o: PWidget, buffer: p_bitmap, w: PRect) {}
pub fn Winner() -> i32 { 0 }
pub fn IACompleteLines(p: l_int) -> l_bool { false }
pub fn ComputerTurn() {}
pub fn SurfaceEH(o: PWidget, Event: PEvent) -> l_bool { false }
pub fn AppEventHandler(o: PWidget, Event: PEvent) -> l_bool { false }
pub fn Main(argc: l_int, argv: *mut l_text) -> l_int { 0 }
pub fn Close() {}