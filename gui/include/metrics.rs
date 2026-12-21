// Rust translation of include/metrics.h (oZone GUI, trunk r248)

pub type l_int = i32;
pub type l_long = i32;
pub type l_bool = i32;
pub type l_ulong = u32;
pub type l_text = *const u8;
pub type l_ptr = *mut ();

pub struct TPoint {
    pub x: l_int, //< x position (horizontal)
    pub y: l_int, //< y position (vertical)
}
pub type PPoint = *mut TPoint;

pub struct TSPoint {
    pub x: l_int,
    pub y: l_int,
    pub z: l_int,
}
pub type PSPoint = *mut TSPoint;

pub struct TRect {
    pub a: TPoint, //< Minimal point (Minimal value of x and y)
    pub b: TPoint, //< Maximum point (Maximum value of x and y)
}
pub type PRect = *mut TRect;

pub struct TSize {
    pub w: l_int, //< Width
    pub h: l_int, //< Height
}
pub type PSize = *mut TSize;

pub fn PointInRect(p: TPoint, r: TRect) -> l_bool { false }
pub fn RectOverlay(r: TRect, d: TRect) -> l_bool { false }
pub fn RectIntersept(i: &mut TRect, r: TRect, d: TRect) {}
pub fn RectMove(d: &mut TRect, r: TRect, p: TPoint) {}
pub fn RectUnMove(d: &mut TRect, r: TRect, p: TPoint) {}
pub fn RectAssign(r: &mut TRect, ax: l_int, ay: l_int, bx: l_int, by: l_int) {}
pub fn PointAssign(p: &mut TPoint, x: l_int, y: l_int) {}
pub fn GetXDelta(r: TRect) -> l_int { 0 }
pub fn GetYDelta(r: TRect) -> l_int { 0 }
pub fn GetWidth(r: TRect) -> l_int { 0 }
pub fn GetHeight(r: TRect) -> l_int { 0 }
pub fn MakeSize(w: l_int, h: l_int) -> TSize { TSize { w, h } }

pub type PList = *mut TBList;
pub fn NewListFromRect(r: TRect) -> PList { todo!() }
pub fn NewListFromRectList(l: PList) -> PList { todo!() }
pub fn NewListFromRectListIntersept(l: PList, r: TRect) -> PList { todo!() }
pub fn AddRectInList(List: PList, ax: l_int, ay: l_int, bx: l_int, by: l_int) {}
pub fn RemoveZoneInListItem(List: PList, A: PListItem, b: TRect) {}
pub fn RemoveZoneInList(l: PList, r: TRect) {}
pub fn RemoveZoneInListV(l: PList, r: TRect) {}
pub fn AddZoneInList(r: TRect) {}
pub fn AddZoneInListEx(List: PList, ax: l_int, ay: l_int, bx: l_int, by: l_int) {}
pub fn RectOverlayList(List: PList, r: TRect) -> l_bool { false }
pub fn SizeAssign(s: &mut TSize, w: l_int, h: l_int) {}
