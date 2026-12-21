// Rust translation of src/text.c (oZone GUI, trunk r248)
pub type l_long = i64;
pub type l_ulong = u32;
pub type l_text = *const u8;
pub type l_char = i8;
pub fn TextLen(t: l_text) -> l_ulong { 0 }
pub fn TextChr(t: l_text, c: l_char) -> l_text { todo!() }
pub fn TextRChr(t: l_text, c: l_char) -> l_text { todo!() }
pub fn TextCompare(a: l_text, b: l_text) -> l_long { 0 }
pub fn TextNCompare(a: l_text, b: l_text, n: l_ulong) -> l_long { 0 }
pub fn TextCaseCompare(a: l_text, b: l_text) -> l_long { 0 }
pub fn TextNCaseCompare(a: l_text, b: l_text, n: l_ulong) -> l_long { 0 }
pub fn TextSqNCaseCompare(sq: l_text, t: l_text, n: l_ulong) -> l_long { 0 }
pub fn TextCopy(d: l_text, s: l_text) -> l_text { todo!() }
pub fn TextNCopy(d: l_text, s: l_text, n: l_ulong) -> l_text { todo!() }
pub fn TextDup(t: l_text) -> l_text { todo!() }
pub fn TextNDup(t: l_text, n: l_ulong) -> l_text { todo!() }
pub fn TextCat(d: l_text, t: l_text) -> l_text { todo!() }
pub fn TextToUpper(d: l_text) -> l_text { todo!() }
pub fn TextToLower(d: l_text) -> l_text { todo!() }
pub fn ToLower(c: l_char) -> l_char { c }
pub fn TextHash(t: l_text) -> l_ulong { 0 }
pub fn InitText() {}
