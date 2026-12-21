// Rust translation of include/scrollbar.h (oZone GUI, trunk r248)
pub type l_text = *const u8;
pub type l_int = i32;
pub type l_ulong = u32;
pub type l_uchar = u8;
pub type l_bool = i32;
pub type PApplication = *mut ();
pub type PWidgetClass = *mut ();
pub type PWidget = *mut ();
pub type PScrollWidget = *mut TScrollWidget;
pub type PScrollbar = *mut TScrollbar;
pub type PEvent = *mut ();
pub type TPoint = TPoint_;

pub struct TWidget;
pub struct TScrollWidget {
    pub o: TWidget,
    pub Scrolled: Option<fn(PScrollWidget, TPoint)>,
    pub OldPos: TPoint,
    pub Pos: TPoint,
    pub RPos: TPoint,
    pub Max: TPoint,
    pub Delta: TPoint,
    pub Vertical: PScrollbar,
    pub Horizontal: PScrollbar,
}
pub struct TScrollbar {
    pub o: TWidget,
    pub Scll: PScrollWidget,
    pub Type: l_uchar,
    pub BarCache: TRect_,
    pub W: l_ulong,
    pub BtnState: l_uchar,
}
pub struct TRect_;
pub struct TPoint_ { pub x: l_int, pub y: l_int }

pub fn SLLWDG(o: *mut TScrollWidget) -> *mut TScrollWidget { o }
pub fn SLLBAR(o: *mut TScrollbar) -> *mut TScrollbar { o }
pub fn InitScrollWidget(o: PScrollWidget, Class: PWidgetClass, App: PApplication, r: TRect_, Type: l_uchar) -> PScrollWidget { todo!() }
pub fn ScrollWidgetEventHandler(o: PWidget, Ev: PEvent) -> l_bool { false }
pub fn ScrollBarChangeType(o: PScrollWidget, Type: l_uchar) {}
pub fn ScrollBarChangeTypeUninserted(o: PScrollWidget, Type: l_uchar) {}
pub fn ScrollBarRedraw(o: PScrollWidget) {}
pub fn ScrollBarScrollTo(i: PScrollWidget, Pos: TPoint_) {}
pub fn ScrollBarSetPosX(i: PScrollWidget, Pos: l_ulong) {}
pub fn ScrollBarSetPosY(i: PScrollWidget, Pos: l_ulong) {}
pub fn ScrollBarSetMaxY(i: PScrollWidget, Max: l_ulong) {}
pub fn ScrollBarSetMaxY2(i: PScrollWidget, Max: l_ulong) {}
pub static mut ScollWidgetClass: PWidgetClass = todo!();
