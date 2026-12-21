//! Color ARGB (0x00RRGGBB, sin canal alfa por ahora) y traduccion al formato
//! nativo del framebuffer (posiciones y tamanos de mascara R/G/B).

/// Color en formato `0x00RRGGBB`.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Color(pub u32);

impl Color {
    pub const fn rgb(r: u8, g: u8, b: u8) -> Self {
        Self(((r as u32) << 16) | ((g as u32) << 8) | (b as u32))
    }

    pub const fn from_u32(v: u32) -> Self {
        Self(v & 0x00FF_FFFF)
    }

    pub const fn r(self) -> u8 {
        ((self.0 >> 16) & 0xFF) as u8
    }

    pub const fn g(self) -> u8 {
        ((self.0 >> 8) & 0xFF) as u8
    }

    pub const fn b(self) -> u8 {
        (self.0 & 0xFF) as u8
    }
}

/// Descripcion del formato de pixel directo RGB de un framebuffer.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct PixelFormat {
    pub r_pos: u8,
    pub r_size: u8,
    pub g_pos: u8,
    pub g_size: u8,
    pub b_pos: u8,
    pub b_size: u8,
}

impl PixelFormat {
    /// Formato tipico VBE/VESA `0x00RRGGBB` (32 bpp).
    pub const fn rgb888() -> Self {
        Self {
            r_pos: 16,
            r_size: 8,
            g_pos: 8,
            g_size: 8,
            b_pos: 0,
            b_size: 8,
        }
    }

    pub const fn is_valid(&self) -> bool {
        self.r_size > 0
            && self.g_size > 0
            && self.b_size > 0
            && self.r_size <= 8
            && self.g_size <= 8
            && self.b_size <= 8
            && (self.r_pos as u32 + self.r_size as u32) <= 32
            && (self.g_pos as u32 + self.g_size as u32) <= 32
            && (self.b_pos as u32 + self.b_size as u32) <= 32
    }

    #[inline]
    fn expand(channel: u8, size: u8) -> u32 {
        // Normaliza el canal de 8 bits al campo de `size` bits del hardware.
        if size >= 8 {
            (channel as u32) << (size - 8)
        } else {
            (channel as u32) >> (8 - size)
        }
    }

    /// Convierte un `Color` al valor de 32 bits que espera el LFB.
    #[inline]
    pub fn encode(&self, c: Color) -> u32 {
        let r = Self::expand(c.r(), self.r_size) << self.r_pos;
        let g = Self::expand(c.g(), self.g_size) << self.g_pos;
        let b = Self::expand(c.b(), self.b_size) << self.b_pos;
        r | g | b
    }

    #[inline]
    fn compress(value: u32, pos: u8, size: u8) -> u8 {
        let mask = ((1u32 << size) - 1) as u32;
        let v = (value >> pos) & mask;
        if size >= 8 {
            (v >> (size - 8)) as u8
        } else {
            ((v << (8 - size)) | (v >> (size.saturating_sub(8 - size)))) as u8
        }
    }

    /// Decodifica un valor nativo del LFB a `Color`.
    #[inline]
    pub fn decode(&self, raw: u32) -> Color {
        Color::rgb(
            Self::compress(raw, self.r_pos, self.r_size),
            Self::compress(raw, self.g_pos, self.g_size),
            Self::compress(raw, self.b_pos, self.b_size),
        )
    }
}
