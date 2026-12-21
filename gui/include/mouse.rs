// Rust translation of include/mouse.h (oZone GUI, trunk r248)
pub type l_text = *const u8;
pub type l_ulong = u32;
pub type l_int = i32;
pub type l_bool = i32;
pub type p_bitmap = *mut ();
pub type PCursor = *mut TCursor;
pub type PMouse = *mut TMouse;
pub type PList = *mut ();
pub type TRect = TRect_;
pub type TMouseState = *mut ();
pub type TPoint = TPoint_;

pub struct TCursor {
    pub Image: p_bitmap,
    pub SpotX: l_ulong,
    pub SpotY: l_ulong,
}
pub struct TMouse {
    pub State: TMouseState,
    pub Moved: l_bool,
    pub Visible: l_bool,
    pub CursorPosition: TRect,
    pub ButtonChanges: l_int,
    pub Cur: PCursor,
    pub PrevScr: p_bitmap,
    pub Speed: l_int,
    pub DblClkSpeed: l_int,
}

pub const MSG_MOUSE_SCLLUP: l_ulong = 0xFFFF1901;
pub const MSG_MOUSE_SCLLDWN: l_ulong = 0xFFFF1902;
pub const BUTTON_LEFT: l_ulong = 0x00000001;
pub const BUTTON_RIGHT: l_ulong = 0x00000002;
pub const BUTTON_MIDDLE: l_ulong = 0x00000004;

pub fn CURSOR_OVER_RECT(r: TRect) -> bool { false }
pub fn CURSOR_IN_RECT(r: TRect) -> bool { false }
pub fn GSSystemMouseInstall() {}
pub fn GSSystemMouseUninstall() {}
pub fn MouseShow() {}
pub fn MouseHide() {}
pub fn MouseSetCursor(Cur: PCursor) {}
pub fn MouseSetCursorNamed(Name: l_text) {}
pub fn MouseSetCursorSpeed(Speed: l_int) {}
pub fn MouseSetDblClkSpeed(Speed: l_int) {}
pub fn _MouseRecap(from: p_bitmap, r: TRect) {}
pub fn __MouseStop() -> l_bool { false }
pub fn __MouseRestart() -> l_bool { false }
pub fn NewCursor(Img: p_bitmap, SpotX: l_int, SpotY: l_int) -> PCursor { todo!() }
