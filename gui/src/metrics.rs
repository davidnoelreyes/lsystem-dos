// Rust translation of src/metrics.c (oZone GUI, trunk r248)
// Implements the metric functions declared in include/metrics.rs.

pub type l_int = i32;
pub type l_long = i32;
pub type l_bool = i32;
pub type l_ulong = u32;

pub struct TPoint { pub x: l_int, pub y: l_int }
pub struct TRect { pub a: TPoint, pub b: TPoint }

pub fn PointAssign(p: &mut TPoint, x: l_int, y: l_int) { p.x = x; p.y = y; }
pub fn PointInRect(p: TPoint, r: TRect) -> l_bool {
    (p.x >= r.a.x && p.y >= r.a.y && p.x <= r.b.x && p.y <= r.b.y)
}
pub fn RectAssign(r: &mut TRect, ax: l_int, ay: l_int, bx: l_int, by: l_int) {
    r.a.x = ax; r.a.y = ay; r.b.x = bx; r.b.y = by;
}
pub fn RectMove(d: &mut TRect, r: TRect, p: TPoint) {
    *d = r;
    d.a.x += p.x; d.a.y += p.y;
    d.b.x += p.x; d.b.y += p.y;
}
pub fn RectUnMove(d: &mut TRect, r: TRect, p: TPoint) {
    *d = r;
    d.a.x -= p.x; d.a.y -= p.y;
    d.b.x -= p.x; d.b.y -= p.y;
}
pub fn GetXDelta(r: TRect) -> l_int { r.b.x - r.a.x }
pub fn GetYDelta(r: TRect) -> l_int { r.b.y - r.a.y }
pub fn GetWidth(r: TRect) -> l_int { r.b.x - r.a.x + 1 }
pub fn GetHeight(r: TRect) -> l_int { r.b.y - r.a.y + 1 }
pub fn RectOverlay(r: TRect, d: TRect) -> l_bool {
    !((r.a.x > d.b.x) || (r.a.y > d.b.y) || (r.b.x < d.a.x) || (r.b.y < d.a.y))
}
pub fn RectIntersept(i: &mut TRect, r: TRect, d: TRect) {
    i.b.x = max(r.a.x, min(r.b.x, d.b.x));
    i.b.y = max(r.a.y, min(r.b.y, d.b.y));
    i.a.x = min(r.b.x, max(r.a.x, d.a.x));
    i.a.y = min(r.b.y, max(r.a.y, d.a.y));
}
pub fn max(a: l_int, b: l_int) -> l_int { if a > b { a } else { b } }
pub fn min(a: l_int, b: l_int) -> l_int { if a < b { a } else { b } }
