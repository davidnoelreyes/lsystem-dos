// Rust translation of include/types.h (oZone GUI, trunk r248)
// C typedefs -> Rust `type` aliases; C macros -> consts/functions.

pub type l_long = i32;
pub type l_int = i32;
pub type l_ubig = u64;
pub type l_bool = i32;
pub type l_char = i8;
pub type l_short = i16;
pub type l_ushort = u16;
pub type l_byte = u8;
pub type l_uchar = u8;
pub type l_word = u32;
pub type l_uint = u32;
pub type l_dword = u32;
pub type l_ulong = u32;

pub type l_text = *const u8;      // C `char*`
pub type l_utext = *const u16;   // Unicode text (l_short*)
pub type l_ptr = *mut ();
pub type t_pointer = *mut ();
pub type t_data = *mut ();
pub type t_message = l_int;

pub type l_uid = [u8; 13]; // Use only 12 first bytes. (13th byte must be '\0') (UTF-8)

pub const TYPE_UNKNOW_BINARY: l_ulong = 0;
pub const TYPE_TEXT: l_ulong = 1;
pub const TYPE_UTEXT: l_ulong = 2;
pub const TYPE_IMAGE: l_ulong = 3;
pub const TYPE_ICON: l_ulong = 4;
pub const TYPE_CURSOR: l_ulong = 5;
pub const TYPE_LIST: l_ulong = 6;
pub const TYPE_FILEREF: l_ulong = 7;
pub const TYPE_FILEREFLIST: l_ulong = 8;

pub const DTYPE_DYNLD: l_ulong = ULONG_ID('D', 'y', 'n', 'L');
pub const DTYPE_DOSEXE: l_ulong = ULONG_ID('D', 'E', 'x', 'e');
pub const DTYPE_DIRECTORY: l_ulong = ULONG_ID('D', 'i', 'r', ' ');

pub const DTYPE_TEXT: l_ulong = 0x00000001;
pub const DTYPE_UTEXT: l_ulong = 0x00000002;
pub const DTYPE_IMAGE: l_ulong = 0x00000003;
pub const DTYPE_ICON: l_ulong = 0x00000004;
pub const DTYPE_CURSOR: l_ulong = 0x00000005;
pub const DTYPE_LIST: l_ulong = 0x00000006;
pub const DTYPE_RESSOURCE: l_ulong = DTYPE_LIST;
pub const DTYPE_FILEREF: l_ulong = 0x00000007;
pub const DTYPE_FILEREFLIST: l_ulong = 0x00000008;
pub const DTYPE_SOUNDSTREAM: l_ulong = 0x00000009;
pub const DTYPE_IWIDGET: l_ulong = 0x00000010;
pub const DTYPE_APPINFO: l_ulong = 0x00000011; // Type not yet defined
pub const DTYPE_BINDATA: l_ulong = 0xFFFFFFFF;

pub struct TBinData {
    pub Data: *mut (),
    pub Size: l_ulong,
}
pub type PBinData = *mut TBinData;

pub struct TSColor {
    pub idx: l_uchar,
    pub r: l_uchar,
    pub g: l_uchar,
    pub b: l_uchar,
}
// SIMPLECOLOR variant (not enabled by default):
// pub type TSColor = u32;
// pub type PSColor = *mut u32;

#[inline]
pub fn LOWORD(w: l_ulong) -> l_ulong {
    ((w << 16) >> 16) as l_ulong
}
#[inline]
pub fn HIWORD(w: l_ulong) -> l_ulong {
    (w >> 16) as l_ulong
}

pub const NULL: *mut () = std::ptr::null_mut();
pub const TRUE: l_bool = 1;
pub const FALSE: l_bool = 0;

#[inline]
pub fn max(a: l_ulong, b: l_ulong) -> l_ulong {
    if a > b { a } else { b }
}
#[inline]
pub fn min(a: l_ulong, b: l_ulong) -> l_ulong {
    if a < b { a } else { b }
}

#[inline]
pub fn ULONG_ID(a: u8, b: u8, c: u8, d: u8) -> l_ulong {
    ((a as l_ulong) << 24) | ((b as l_ulong) << 16) | ((c as l_ulong) << 8) | (d as l_ulong)
}
#[inline]
pub fn LONG_ID(d: u8, c: u8, b: u8, a: u8) -> l_ulong {
    ((a as l_ulong) << 24) | ((b as l_ulong) << 16) | ((c as l_ulong) << 8) | (d as l_ulong)
}
#[inline]
pub fn ULID_A(v: l_ulong) -> u8 { ((v & 0xFF000000) >> 24) as u8 }
#[inline]
pub fn ULID_B(v: l_ulong) -> u8 { ((v & 0x00FF0000) >> 16) as u8 }
#[inline]
pub fn ULID_C(v: l_ulong) -> u8 { ((v & 0x0000FF00) >> 8) as u8 }
#[inline]
pub fn ULID_D(v: l_ulong) -> u8 { (v & 0x000000FF) as u8 }

pub struct TIcon {
    pub Instances: l_ulong,
    pub Icon16: *mut (),
    pub Icon32: *mut (),
    pub Icon48: *mut (),
}
