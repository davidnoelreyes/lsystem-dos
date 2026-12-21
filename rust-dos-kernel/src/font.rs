//! Tipografia bitmap 8x16 (IBM VGA 8x16, 256 glifos, 4096 bytes).
//! Origen de los datos: `lib/fonts/font_8x16.c` del kernel Linux (GPL-2.0),
//! a su vez generado desde la ROM de fuentes VGA.

pub const GLYPH_WIDTH: u32 = 8;
pub const GLYPH_HEIGHT: u32 = 16;

/// Datos de la fuente: 16 bytes por glifo, MSB = pixel izquierdo.
pub static FONT_DATA: &[u8; 4096] = include_bytes!("../../assets/font8x16.bin");

/// Devuelve la fila `row` (0..16) de un glifo ASCII.
#[inline]
pub fn glyph_row(ch: u8, row: u32) -> u8 {
    FONT_DATA[(ch as usize) * 16 + (row as usize)]
}

/// Map Unicode char to CP437 glyph byte (best-effort for Spanish).
pub fn char_to_cp437(c: char) -> u8 {
    match c {
        '\n' | '\r' => b'\n',
        '\t' => b'\t',
        '\x08' => 0x08,
        '\x1B' => 0x1B,
        ' '..='~' => c as u8,
        // Spanish / Latin accents (CP437)
        'á' => 0xA0, 'í' => 0xA1, 'ó' => 0xA2, 'ú' => 0xA3,
        'ñ' => 0xA4, 'Ñ' => 0xA5, 'ª' => 0xA6, 'º' => 0xA7,
        '¿' => 0xA8, '¡' => 0xAD,
        'é' => 0x82, 'ü' => 0x81, 'É' => 0x90, 'Ü' => 0x9A,
        'Á' => 0xB5, 'Í' => 0xD6, 'Ó' => 0xE0, 'Ú' => 0xE9,
        'à' => 0x85, 'è' => 0x8A, 'ì' => 0x8D, 'ò' => 0x95, 'ù' => 0x97,
        'ä' => 0x84, 'ë' => 0x89, 'ï' => 0x8B, 'ö' => 0x94,
        'â' => 0x83, 'ê' => 0x88, 'î' => 0x8C, 'ô' => 0x93, 'û' => 0x96,
        'ç' => 0x87, 'Ç' => 0x80,
        '€' => 0xEE, // approximation in some fonts; may show as epsilon
        '·' => 0xFA,
        '¬' => 0xAA,
        '°' => 0xF8,
        '±' => 0xF1,
        '²' => 0xFD,
        'µ' => 0xE6,
        '«' => 0xAE, '»' => 0xAF,
        _ => b'?',
    }
}
