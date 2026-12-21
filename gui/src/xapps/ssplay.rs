// Rust translation of src/xapps/ssplay.c (oZone GUI, trunk r248)
pub type l_ulong = u32;
pub type l_text = *const u8;
pub type l_int = i32;
pub type l_bool = i32;
pub type l_uchar = u8;
pub type p_bitmap = *mut ();
pub type PWidget = *mut TWidget;
pub type PEvent = *mut ();
pub type PListview = *mut ();
pub type PPlaylistItem = *mut ();

pub const AppVersion: l_ulong = ULONG_ID(0, 0, 0, 1);
pub static AppName: [l_char; 6] = *b"ssplay";

pub static mut SStreamClass: PWidgetClass = todo!();

pub struct TWidget;
pub struct TRect { pub a: TPoint_, pub b: TPoint_ }
pub struct TPoint_ { pub x: l_int, pub y: l_int }

pub fn SStreamLoad(file: l_text, name: l_text) {}
pub fn PlaylistItemFree(o: PPlaylistItem) {}
pub fn PlaylistAddItem(o: PListview, file: l_text, name: l_text, sec: l_int) -> PPlaylistItem { todo!() }
pub fn LoadPlaylist(file: l_text) {}
pub fn SavePlayList(file: l_text) {}
pub fn PlayListUpdateElement(i: PPlaylistItem) {}
pub fn PlayListGoNext() {}
pub fn PlayListGoPrev() {}
pub fn TimerPoll(arg: *mut ()) {}
pub fn SlideNotify(o: PSlider, Ctx: l_uchar, Value: l_ulong) {}
pub fn AppEventHandler(o: PWidget, Ev: PEvent) -> l_bool { false }
pub fn Main(argc: l_int, argv: *mut l_text) -> l_int { 0 }
pub fn Close() {}