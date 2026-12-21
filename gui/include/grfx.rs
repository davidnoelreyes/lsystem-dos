// Rust translation of include/grfx.h (oZone GUI, trunk r248)
pub type l_int = i32;
pub type l_long = i32;
pub type l_ulong = u32;
pub type l_bool = i32;
pub type l_text = *const u8;
pub type l_color = i32;
pub type p_bitmap = *mut ();
pub type FONT = *mut ();
pub type BITMAP = *mut ();
pub type PRect = *mut ();

pub struct TRect { pub a: TPoint, pub b: TPoint }
pub struct TPoint { pub x: l_int, pub y: l_int }
pub struct PRect2;

pub fn DrawDotLineVertical(place: BITMAP, x: l_int, y: l_int, h: l_int, c: l_color) {}
pub fn DrawDotLineHorizontal(place: BITMAP, x: l_int, y: l_int, w: l_int, c: l_color) {}
pub fn DrawDotRect(place: BITMAP, r: TRect, c: l_color) {}
pub fn Rect3D(Bmp: p_bitmap, x1: l_int, y1: l_int, x2: l_int, y2: l_int, c1: l_int, c2: l_int) {}
pub fn FontCharLength(f: FONT, ch: i32) -> l_ulong { 0 }
pub fn FontTextLengthEx(f: FONT, Txt: l_text, End: l_text, p: l_bool) -> l_ulong { 0 }
pub fn DrawTextEx(bmp: p_bitmap, f: FONT, x: l_long, y: l_long, Txt: l_text, End: l_text, color: l_int, p: l_bool) {}
pub fn WhereInText(f: FONT, x: l_long, Txt: l_text, End: l_text) -> l_text { todo!() }
pub fn WhereInTextMultiLines(f: FONT, x: l_long, y: l_long, Txt: l_text, End: l_text, p: l_bool) -> l_text { todo!() }
pub fn LocatePointText(f: FONT, Txt: l_text, p: l_text, dy: &mut l_long, dx: &mut l_long, pw: l_bool) {}
pub fn DrawNiceTextCenter(bmp: p_bitmap, f: FONT, x: l_long, y: l_long, w: l_ulong, Txt: l_text, color: l_int) {}
pub fn DrawNiceText(bmp: p_bitmap, f: FONT, x: l_long, y: l_long, w: l_ulong, Txt: l_text, color: l_int) {}
pub fn TextSize(f: FONT, Txt: l_text, w: &mut l_ulong, h: &mut l_ulong) {}
pub fn ImageGreyScale(s: p_bitmap) {}
pub fn ImageNewGreyScaled(s: p_bitmap) -> p_bitmap { todo!() }
pub fn ImageNewGreyScaleWithMask(s: p_bitmap) -> p_bitmap { todo!() }
pub fn GetClip(bmp: p_bitmap, r: PRect) {}
pub fn set_clip(bmp: p_bitmap, x: l_int, y: l_int, x2: l_int, y2: l_int) {}
pub fn draw_sprite_greyscale(dest: p_bitmap, src: p_bitmap, d_x: l_int, d_y: l_int) {}
pub fn draw_sprite_tile(dest: p_bitmap, src: p_bitmap, x: l_int, y: l_int, w: l_int, h: l_int) {}
