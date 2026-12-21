// Rust translation of src/xlib/widget/spliter.c (oZone GUI, trunk r248)
pub type l_long = i32;
pub type l_int = i32;
pub type l_char = i8;
pub type l_ulong = u32;
pub type l_bool = i32;
pub type l_text = *const u8;
pub type p_bitmap = *mut ();
pub type PWidget = *mut TWidget;
pub type PList = *mut ();
pub type PSpliter = *mut TSpliter;
pub type PApplication = *mut ();
pub type PEvent = *mut ();

pub struct TWidget;
pub struct TSpliter {
    pub o: TWidget,
    pub Mode: l_byte,
    pub Moving: l_bool,
}
pub type l_byte = u8;

pub struct TRect { pub a: TPoint_, pub b: TPoint_ }
pub struct TPoint_ { pub x: l_int, pub y: l_int }

pub fn RectSelfRealtive(d: PRect, s: TRect) {}
pub fn _CalculatesZones(o: PWidget, p: TRect) -> PList { todo!() }
pub fn _ResizeZone(o: PWidget, z: TRect, nz: TRect) {}
pub fn _WidgetAutosize(o: PWidget, p: TRect, r: TRect) {}
pub fn SpliterCalculateMoveLimits(s: PSpliter) {}
pub fn SpliterMoveOnLeft(o: PWidget, s: PSpliter, Zones: PList, mv: l_int) {}
pub fn SpliterMoveOnRight(o: PWidget, s: PSpliter, Zones: PList, mv: l_int) {}
pub fn SpliterMagnetVertical(o: PWidget, mys: PSpliter, mv: l_int) {}
pub fn SpliterMoveOnTop(o: PWidget, s: PSpliter, Zones: PList, mv: l_int) {}
pub fn SpliterMoveOnBottom(o: PWidget, s: PSpliter, Zones: PList, mv: l_int) {}
pub fn SpliterMagnetHorizontal(o: PWidget, mys: PSpliter, mv: l_int) {}
pub fn SpliterEventHandler(o: PWidget, Ev: PEvent) -> l_bool { false }
pub fn SpliterDraw(o: PWidget, buffer: p_bitmap, w: PRect) {}
pub fn CreateSpliter(App: PApplication, r: TRect, Class: PWidgetClass, Mode: l_ulong) -> PSpliter { todo!() }
pub fn CreateVSpliter(App: PApplication, r: TRect) -> PWidget { todo!() }
pub fn CreateHSpliter(App: PApplication, r: TRect) -> PWidget { todo!() }
pub fn InitSpliters() {}