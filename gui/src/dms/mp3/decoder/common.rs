// Rust translation of dms/mp3/decoder/common.c (oZone GUI, trunk r248)
pub type l_int = i32;
pub type l_ulong = u32;
pub type l_text = *const u8;
pub type l_bool = i32;

pub fn frame_align(buf: *mut (), len: l_ulong) -> l_ulong { todo!() }
pub fn scale_table_hq(t: l_int, q: l_int) -> *mut () { todo!() }
pub fn quantize_stereo(pSrc: *mut (), pDst: *mut (), ch: l_int, sf: *mut ()) { todo!() }
