// Rust translation of include/image.h (oZone GUI, trunk r248)

pub type l_text = *const u8;
pub type p_bitmap = *mut ();
pub type PImage = *mut ();

pub fn LoadImage(szFileName: l_text) -> p_bitmap { todo!() }
pub fn DestroyImage(bmp: p_bitmap) {}
