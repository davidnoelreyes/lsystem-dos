// Rust translation of src/image.c (oZone GUI, trunk r248)
pub type l_text = *const u8;
pub type l_char = i8;
pub type l_int = i32;
pub type p_bitmap = *mut ();
pub type PAppData = *mut ();

pub fn ImageInvert(bmp: p_bitmap) -> p_bitmap { todo!() }
pub fn ImageFlip(bmp: p_bitmap, angle: l_char) -> p_bitmap { todo!() }
pub fn ImageResize(bmp: p_bitmap, w: l_int, h: l_int) -> p_bitmap { todo!() }
pub fn LoadImage(szFileName: l_text) -> p_bitmap { todo!() }
pub fn DestroyImage(bmp: p_bitmap) {}
