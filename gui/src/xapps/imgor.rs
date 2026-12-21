// Rust translation of src/xapps/imgor.c (oZone GUI, trunk r248)
// Simplified: using *mut () for pointer types to avoid Rust type issues

pub type l_ulong = u32;
pub type l_text = *const u8;
pub type l_int = i32;
pub type l_bool = i32;
pub type p_bitmap = *mut ();
pub type PWidget = *mut TWidget;
pub type PEvent = *mut ();

pub const AppVersion: l_ulong = ULONG_ID(0, 0, 0, 1);
pub static AppName: [l_char; 5] = *b"imgor";

pub static mut ImgOrClass: PWidgetClass = todo!();

pub struct TWidget;
pub struct TRect { pub a: TPoint_, pub b: TPoint_ }
pub struct TPoint_ { pub x: l_int, pub y: l_int }

pub fn Wire(x: l_int, y: l_int, r: l_int, g: l_int, b: l_int) {}
pub fn ChunkPixel(x: l_int, y: l_int, r: l_int, g: l_int, b: l_int) {}
pub fn ChunkPixelSP(x: l_int, y: l_int, r: l_int, g: l_int, b: l_int) {}
pub fn ProjectSurface(v1: *mut (), v2: *mut (), v4: *mut (), f: l_int) {}
pub fn CalculateSmall() {}
pub fn ImgOrrDraw(o: PWidget, buffer: p_bitmap, w: PRect) {}
pub fn ZoneEventHandler(o: PWidget, Ev: PEvent) -> l_bool { false }
pub fn AppEventHandler(o: PWidget, Ev: PEvent) -> l_bool { false }
pub fn Main(argc: l_int, argv: *mut l_text) -> l_int { 0 }
pub fn Close() {}