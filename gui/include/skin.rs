// Rust translation of include/skin.h (oZone GUI, trunk r248)
pub type l_text = *const u8;
pub type l_short = i16;
pub type l_color = i32;
pub type l_bool = i32;
pub type p_bitmap = *mut ();
pub type FONT = *mut ();
pub type TSColor = *mut TSColor_;
pub type PSkin = *mut TSkin;

pub struct TSkin {
    pub Name: l_text,
    pub Left: l_short,
    pub Top: l_short,
    pub Right: l_short,
    pub Bottom: l_short,
    pub Skin: p_bitmap,
    pub Font: FONT,
    pub FontColor: l_color,
    pub Next: PSkin,
    pub Prev: PSkin,
}
pub struct TSColor_ { pub idx: u8, pub r: u8, pub g: u8, pub b: u8 }

pub static mut SkinItems: PSkin = todo!();
pub fn GetSkinItem(szName: l_text) -> PSkin { todo!() }
pub fn DrawSkin(out: p_bitmap, si: PSkin, x1: l_int, y1: l_int, x2: l_int, y2: l_int) {}
pub fn SkinSystemInstall() {}
pub fn GetColor(c: TSColor_) -> l_color { 0 }
pub static mut SysColors: [l_color; 14] = todo!();
pub static mut UseSkins: l_bool = false;
