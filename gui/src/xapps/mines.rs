// Rust translation of src/xapps/mines.c (oZone GUI, trunk r248)
pub type l_ulong = u32;
pub type l_text = *const u8;
pub type l_int = i32;
pub type l_bool = i32;
pub type p_bitmap = *mut ();
pub type PWidget = *mut TWidget;
pub type PEvent = *mut ();

pub const AppVersion: l_ulong = ULONG_ID(0, 0, 1, 0);
pub static AppName: [l_char; 5] = *b"mines";

pub static mut MinesClass: PWidgetClass = todo!();

pub struct TWidget;
pub struct TPoint { pub x: l_int, pub y: l_int }
pub struct TRect { pub a: TPoint, pub b: TPoint }

pub fn CountMines(total: *mut l_int, marked: *mut l_int, good: *mut l_int) {}
pub fn GetMinesAround(x: l_int, y: l_int) -> l_int { 0 }
pub fn OpenMinesAround(x: l_int, y: l_int) {}
pub fn FieldDraw(o: PWidget, buffer: p_bitmap, w: PRect) {}
pub fn GetFieldUnder(p: *mut TPoint, m: TPoint) {}
pub fn FieldEH(o: PWidget, Event: PEvent) -> l_bool { false }
pub fn NewRandomPoint(p: *mut TPoint) {}
pub fn GenerateMineSource() {}
pub fn ResetCounter() {}
pub fn ChangeSize(nw: l_int, nh: l_int) {}
pub fn AppEventHandler(o: PWidget, Event: PEvent) -> l_bool { false }
pub fn Main(argc: l_int, argv: *mut l_text) -> l_int { 0 }
pub fn Close() {}