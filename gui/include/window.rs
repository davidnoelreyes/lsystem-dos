// Rust translation of include/window.h (oZone GUI, trunk r248)
pub type l_text = *const u8;
pub type l_ulong = u32;
pub type l_int = i32;
pub type l_bool = i32;
pub type PApplication = *mut ();
pub type TRect = TRect_;
pub type PWindow = *mut TWindow;
pub type PProgressBar = *mut ();
pub type PLabel = *mut ();
pub type PErrorHandler = *mut ();
pub type PIcon = *mut ();
pub type PCursor = *mut ();

pub struct TWidget;
pub struct TSize { pub w: l_int, pub h: l_int }
pub struct TWindow {
    pub o: TWidget,
    pub Caption: l_text,
    pub WindowFlags: l_ulong,
    pub WindowStates: l_ulong,
    pub Bounds: TRect,
    pub Icon: PIcon,
    pub Cursor: PCursor,
    pub MaxSize: TSize,
    pub MinSize: TSize,
}

pub const WF_FRAME: l_ulong = 0x00000001;
pub const WF_CAPTION: l_ulong = 0x00000002;
pub const WF_MAXIMIZE: l_ulong = 0x00000004;
pub const WF_MINIMIZE: l_ulong = 0x00000008;
pub const WF_RESIZE: l_ulong = 0x00000010;
pub const WF_MAINWINDOW: l_ulong = 0x00000020;
pub const WF_UNMOVEABLE: l_ulong = 0x00000040;
pub const WF_UNSELECTABLE: l_ulong = 0x00000080;
pub const WF_DOUBLEBUFFER: l_ulong = 0x00000100;
pub const WF_CENTERED: l_ulong = 0x00000200;
pub const WF_NORMAL: l_ulong = WF_FRAME | WF_CAPTION | WF_MAXIMIZE | WF_MINIMIZE;
pub const WS_MAXIMIZED: l_ulong = 0x00000001;
pub const WS_MINIMIZED: l_ulong = 0x00000002;
pub const WS_MODAL: l_ulong = 0x00000008;
pub const WM_CLOSE: l_ulong = 0xFFFF4101;
pub const WM_ABOUT: l_ulong = 0xFFFF4102;
pub const WM_NEWWINDOW: l_ulong = 0xFFFF4104;
pub const WM_CLOSEWINDOW: l_ulong = 0xFFFF4108;

pub fn WINDOW(w: *mut TWindow) -> *mut TWindow { w }
pub fn WindowSetCaptionEx(o: PWindow, Caption: l_text) {}
pub fn WindowSetCaption(o: PWindow, Caption: l_text, ...) {}
pub fn CreateWindow(App: PApplication, r: TRect, szCaption: l_text, flags: l_ulong) -> PWindow { todo!() }
pub fn MessageBox(App: PApplication, Title: l_text, Message: l_text, Flags: l_ulong) -> l_ulong { 0 }
pub fn WindowInit(w: PWindow, App: PApplication, r: TRect, szCaption: l_text, flags: l_ulong) -> PWindow { todo!() }
pub const MBB_OK: l_ulong = 0x000000100;
pub const MBB_OKCANCEL: l_ulong = 0x000000200;
pub const MBB_YESNO: l_ulong = 0x000000400;
pub const MBB_YESNOCANCEL: l_ulong = 0x000000800;
pub const MBB_YESYESALLNOCANCEL: l_ulong = 0x000001000;
pub const MBI_WARNING: l_ulong = 0x000000001;
pub const MBI_QUESTION: l_ulong = 0x000000002;
pub const MBI_ERROR: l_ulong = 0x000000004;
pub const MBI_INFORMATION: l_ulong = 0x000000008;
pub static mut WINDOW_MaximizeArea: TRect = todo!();
