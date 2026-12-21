// Rust translation of include/font.h (oZone GUI, trunk r248)
pub type l_text = *const u8;
pub type l_ulong = u32;
pub type l_uchar = u8;
pub type l_ushort = u16;
pub type PList = *mut ();
pub type PFontFace = *mut TFontFace;
pub type PFontSize = *mut TFontSize;
pub type PFontGlyph = *mut TFontGlyph;
pub type FONT = *mut ();

pub struct FONT;
pub fn FontLoad(szFilename: l_text) -> FONT { todo!() }
pub static mut default_font: FONT = todo!();

// NEWFONTSYS section (freetype):
pub struct TFontFace {
    pub Name: l_text,
    pub face: *mut (),
    pub FontSizesCache: PList,
}
pub struct TFontGlyph {
    pub Type: l_uchar,
    pub Width: l_ushort,
    pub Height: l_ushort,
    pub DeltaX: l_ushort,
    pub Data: *mut (),
}
pub struct TFontSize {
    pub Face: PFontFace,
    pub PixelSize: l_ushort,
    pub DeltaY: l_ushort,
    pub Glyphs: PList,
}
