// Rust translation of src/xapps/rundos.c (oZone GUI, trunk r248)
pub type l_ulong = u32;
pub type l_text = *const u8;
pub type l_int = i32;
pub type l_bool = i32;
pub type p_bitmap = *mut ();
pub type PWidget = *mut TWidget;
pub type PEvent = *mut ();

pub const AppVersion: l_ulong = ULONG_ID(0, 0, 0, 1);
pub static AppName: [l_char; 6] = *b"rundos";

pub static mut RunDosClass: PWidgetClass = todo!();

pub struct TWidget;
pub struct TRect { pub a: TPoint_, pub b: TPoint_ }
pub struct TPoint_ { pub x: l_int, pub y: l_int }

pub fn Main(argc: l_int, argv: *mut l_text) -> l_int { 0 }
pub fn Close() {}