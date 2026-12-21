// Rust translation of include/utext.h (oZone GUI, trunk r248)
pub type l_utext = *const u16;
pub type l_short = i16;
pub type l_ulong = u32;

pub fn UTextLen(t: l_utext) -> l_ulong { 0 }
pub fn UTextChr(t: l_utext, c: l_short) -> l_utext { todo!() }
pub fn UTextRChr(t: l_utext, c: l_short) -> l_utext { todo!() }
pub fn UTextCompare(a: l_utext, b: l_utext) -> i64 { 0 }
pub fn UTextNCompare(a: l_utext, b: l_utext, n: l_ulong) -> i64 { 0 }
pub fn UTextCaseCompare(a: l_utext, b: l_utext) -> i64 { 0 }
pub fn UTextNCaseCompare(a: l_utext, b: l_utext, n: l_ulong) -> i64 { 0 }
pub fn UTextSqNCaseCompare(sq: l_utext, t: l_utext, n: l_ulong) -> i64 { 0 }
pub fn UTextCopy(d: l_utext, s: l_utext) -> l_utext { todo!() }
pub fn UTextNCopy(d: l_utext, s: l_utext, n: l_ulong) -> l_utext { todo!() }
pub fn UTextDup(t: l_utext) -> l_utext { todo!() }
pub fn UTextNDup(t: l_utext, n: l_ulong) -> l_utext { todo!() }
pub fn UTextCat(d: l_utext, t: l_utext) -> l_utext { todo!() }
pub fn InitUText() {}
pub fn UToLower(c: l_short) -> l_short { c }
pub fn UToUpper(c: l_short) -> l_short { c }
