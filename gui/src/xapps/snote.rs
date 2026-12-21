// Rust translation of src/xapps/snote.c (oZone GUI, trunk r248)
pub type l_ulong = u32;
pub type l_text = *const u8;
pub type l_int = i32;
pub type l_bool = i32;
pub type p_bitmap = *mut ();
pub type PWidget = *mut TWidget;
pub type PEvent = *mut ();

pub const UID: l_ulong = ULONG_ID('S', 'T', 'N', 'O');
pub const AppVersion: l_ulong = ULONG_ID(0, 0, 0, 2);
pub static AppName: [l_char; 6] = *b"snote";

pub static mut NoteClass: PWidgetClass = todo!();

pub struct TWidget;
pub struct TRect { pub a: TPoint_, pub b: TPoint_ }
pub struct TPoint_ { pub x: l_int, pub y: l_int }

pub fn NOTENew() {}
pub fn WidgetNoteEH(o: PWidget, Ev: PEvent) -> l_bool { false }
pub fn WidgetNoteDraw(o: PWidget, buffer: p_bitmap, w: PRect) {}
pub fn NOTEFree(Data: *mut ()) {}
pub fn CreateNote(Note: *mut ()) -> *mut () { todo!() }
pub fn NOTELoadFile(szFile: l_text) {}
pub fn NOTESaveFile(szFile: l_text) {}
pub fn AppEventHandler(o: PWidget, Event: PEvent) -> l_bool { false }
pub fn NewNoteEventHandler(o: PWidget, Event: PEvent) -> l_bool { false }
pub fn Main(argc: l_int, argv: *mut l_text) -> l_int { 0 }
pub fn Close() {}