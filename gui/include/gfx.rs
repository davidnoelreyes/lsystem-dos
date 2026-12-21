// Rust translation of include/gfx.h (oZone GUI, trunk r248)
pub type l_int = i32;
pub type l_color = i32;
pub type TRect = TRect_;
pub type p_bitmap = *mut ();

pub struct TRect_;
pub struct TRect {
    pub a: TRect_,
    pub b: TRect_,
}
pub fn DrawDotLineVertical(place: p_bitmap, x: l_int, y: l_int, h: l_int, c: l_color) {}
pub fn DrawDotLineHorizontal(place: p_bitmap, x: l_int, y: l_int, w: l_int, c: l_color) {}
pub fn DrawDotRect(place: p_bitmap, r: TRect, c: l_color) {}
pub fn Rect3D(Bmp: p_bitmap, x1: l_int, y1: l_int, x2: l_int, y2: l_int, c1: l_int, c2: l_int) {}
pub fn FontCharLength(f: FONT_, ch: i32) -> l_ulong { 0 }
pub fn FontTextLengthEx(f: FONT_, Txt: l_text, End: l_text, p: l_bool) -> l_ulong { 0 }
pub fn DrawTextEx(bmp: p_bitmap, f: FONT_, x: l_long, y: l_long, Txt: l_text, End: l_text, color: l_int, p: l_bool) {}
pub fn WhereInText(f: FONT_, x: l_long, Txt: l_text, End: l_text) -> l_text { todo!() }
pub fn WhereInTextMultiLines(f: FONT_, x: l_long, y: l_long, Txt: l_text, End: l_text, p: l_bool) -> l_text { todo!() }
pub fn LocatePointText(f: FONT_, Txt: l_text, p: l_text, dy: &mut l_long, dx: &mut l_long, pw: l_bool) {}
pub fn DrawNiceTextCenter(bmp: p_bitmap, f: FONT_, x: l_long, y: l_long, w: l_ulong, Txt: l_text, color: l_int) {}
pub fn DrawNiceText(bmp: p_bitmap, f: FONT_, x: l_long, y: l_long, w: l_ulong, Txt: l_text, color: l_int) {}
pub fn TextSize(f: FONT_, Txt: l_text, w: &mut l_ulong, h: &mut l_ulong) {}
pub fn ImageGreyScale(s: p_bitmap) {}
pub fn ImageNewGreyScaled(s: p_bitmap) -> p_bitmap { todo!() }
pub fn ImageNewGreyScaleWithMask(s: p_bitmap) -> p_bitmap { todo!() }
pub fn GetClip(bmp: p_bitmap, r: PRect) {}
pub fn set_clip(bmp: p_bitmap, x: l_int, y: l_int, x2: l_int, y2: l_int) {}
pub fn draw_sprite_greyscale(dest: p_bitmap, src: p_bitmap, d_x: l_int, d_y: l_int) {}
pub fn draw_sprite_tile(dest: p_bitmap, src: p_bitmap, x: l_int, y: l_int, w: l_int, h: l_int) {}
