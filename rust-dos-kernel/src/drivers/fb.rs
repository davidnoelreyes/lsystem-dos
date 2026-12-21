//! Framebuffer lineal (LFB) de 32 bpp entregado por Multiboot2 (VESA/VBE).

use crate::boot::FramebufferTag;
use crate::font::{self, GLYPH_HEIGHT, GLYPH_WIDTH};
use win11_shell::{Color, PixelFormat};

pub struct Framebuffer {
    addr: *mut u32,
    width: u32,
    height: u32,
    /// Cantidad de pixeles u32 por fila (pitch / 4).
    stride: u32,
    format: PixelFormat,
}

// El kernel del Hito 1 es monohilo y el framebuffer solo se usa desde el hilo
// principal; no se envia entre hilos.
impl Framebuffer {
    /// Crea el framebuffer a partir de la etiqueta Multiboot2.
    pub fn from_tag(tag: &FramebufferTag) -> Result<Self, &'static str> {
        if tag.fb_type != 1 {
            return Err("se requiere framebuffer RGB directo (fb_type=1)");
        }
        if tag.bpp != 32 {
            return Err("se requiere framebuffer de 32 bpp");
        }
        if tag.width == 0 || tag.height == 0 || tag.width > 8192 || tag.height > 8192 {
            return Err("dimensiones de framebuffer invalidas");
        }
        if tag.addr == 0 {
            return Err("direccion de framebuffer nula");
        }
        let pitch = tag.pitch as u64;
        if pitch < tag.width as u64 * 4 {
            return Err("pitch del framebuffer menor que width*4");
        }
        let end = tag.addr.saturating_add(pitch * tag.height as u64);
        // El stub de arranque solo mapea los primeros 4 GiB (identidad).
        if end > 0x1_0000_0000 {
            return Err("framebuffer fuera del mapeo identidad de 4 GiB");
        }

        let format = PixelFormat {
            r_pos: tag.red_pos,
            r_size: tag.red_size,
            g_pos: tag.green_pos,
            g_size: tag.green_size,
            b_pos: tag.blue_pos,
            b_size: tag.blue_size,
        };
        if !format.is_valid() {
            return Err("mascaras de color del framebuffer no soportadas");
        }

        Ok(Self {
            addr: tag.addr as usize as *mut u32,
            width: tag.width,
            height: tag.height,
            stride: (pitch / 4) as u32,
            format,
        })
    }

    pub fn width(&self) -> u32 {
        self.width
    }

    pub fn height(&self) -> u32 {
        self.height
    }

    pub fn stride(&self) -> u32 {
        self.stride
    }

    pub fn pitch_bytes(&self) -> u32 {
        self.stride * 4
    }

    pub fn addr(&self) -> usize {
        self.addr as usize
    }

    pub fn format(&self) -> PixelFormat {
        self.format
    }

    #[inline]
    fn raw(&self, color: Color) -> u32 {
        self.format.encode(color)
    }

    /// Rellena toda la pantalla con un color.
    pub fn clear(&mut self, color: Color) {
        let raw = self.raw(color);
        let stride = self.stride as usize;
        unsafe {
            for y in 0..self.height as usize {
                let row = self.addr.add(y * stride);
                for x in 0..self.width as usize {
                    core::ptr::write_volatile(row.add(x), raw);
                }
            }
        }
    }

    /// Lee un pixel (recortado a los limites de la pantalla).
    #[inline]
    pub fn get_pixel(&self, x: u32, y: u32) -> Color {
        if x >= self.width || y >= self.height {
            return Color(0);
        }
        let index = (y as usize) * (self.stride as usize) + (x as usize);
        let raw = unsafe { core::ptr::read_volatile(self.addr.add(index)) };
        self.format.decode(raw)
    }

    /// Escribe un pixel (recortado a los limites de la pantalla).
    #[inline]
    pub fn put_pixel(&mut self, x: u32, y: u32, color: Color) {
        if x >= self.width || y >= self.height {
            return;
        }
        let raw = self.raw(color);
        let index = (y as usize) * (self.stride as usize) + (x as usize);
        unsafe {
            core::ptr::write_volatile(self.addr.add(index), raw);
        }
    }

    /// Rectangulo solido con recorte.
    pub fn fill_rect(&mut self, x: i32, y: i32, w: u32, h: u32, color: Color) {
        if w == 0 || h == 0 {
            return;
        }
        let x0 = x.max(0) as u32;
        let y0 = y.max(0) as u32;
        let x1 = (x as i64 + w as i64).min(self.width as i64).max(0) as u32;
        let y1 = (y as i64 + h as i64).min(self.height as i64).max(0) as u32;
        if x0 >= x1 || y0 >= y1 {
            return;
        }
        let raw = self.raw(color);
        let stride = self.stride as usize;
        unsafe {
            for py in y0..y1 {
                let row = self.addr.add((py as usize) * stride);
                for px in x0..x1 {
                    core::ptr::write_volatile(row.add(px as usize), raw);
                }
            }
        }
    }

    /// Dibuja un glifo 8x16 usando la fuente VGA integrada.
    pub fn draw_glyph(&mut self, ch: u8, x: u32, y: u32, fg: Color, bg: Color) {
        if x + GLYPH_WIDTH > self.width || y + GLYPH_HEIGHT > self.height {
            return;
        }
        let fg_raw = self.raw(fg);
        let bg_raw = self.raw(bg);
        let stride = self.stride as usize;
        unsafe {
            for row in 0..GLYPH_HEIGHT {
                let bits = font::glyph_row(ch, row);
                let dst = self
                    .addr
                    .add(((y + row) as usize) * stride + (x as usize));
                for col in 0..GLYPH_WIDTH {
                    let on = (bits & (0x80 >> col)) != 0;
                    core::ptr::write_volatile(dst.add(col as usize), if on { fg_raw } else { bg_raw });
                }
            }
        }
    }

    /// Dibuja texto. ASCII se usa directo; bytes UTF-8 se mapean a CP437 cuando es posible.
    pub fn draw_text(&mut self, text: &str, x: u32, y: u32, fg: Color, bg: Color) {
        let mut cx = x;
        for ch in text.chars() {
            let glyph = crate::font::char_to_cp437(ch);
            let g = if glyph == 0 { b'?' } else { glyph };
            self.draw_glyph(g, cx, y, fg, bg);
            cx += GLYPH_WIDTH;
        }
    }

    /// Dibuja bytes CP437 directos (incluye 0x80..0xFF).
    pub fn draw_text_cp437(&mut self, bytes: &[u8], x: u32, y: u32, fg: Color, bg: Color) {
        let mut cx = x;
        for &b in bytes {
            let g = if b == b'\n' || b == b'\r' || b == b'\t' { b' ' } else { b };
            self.draw_glyph(g, cx, y, fg, bg);
            cx += GLYPH_WIDTH;
        }
    }

    /// Desplaza hacia arriba las filas `first_y..last_y` en `pixels` lineas y
    /// limpia la banda inferior con `bg`. Se usa para el scroll de la consola.
    pub fn scroll_up(&mut self, first_y: u32, last_y: u32, pixels: u32, bg: Color) {
        if pixels == 0 || first_y >= last_y || pixels > last_y - first_y {
            return;
        }
        let stride = self.stride as usize;
        let width = self.width as usize;
        let fill = self.raw(bg);
        let copy_rows_end = last_y - pixels;

        unsafe {
            // Copiar hacia arriba (origen siempre por delante del destino).
            let mut y = first_y;
            while y < copy_rows_end {
                let src = self.addr.add(((y + pixels) as usize) * stride);
                let dst = self.addr.add((y as usize) * stride);
                for x in 0..width {
                    let v = core::ptr::read_volatile(src.add(x));
                    core::ptr::write_volatile(dst.add(x), v);
                }
                y += 1;
            }
            // Limpiar la banda inferior descubierta.
            let mut y2 = copy_rows_end;
            while y2 < last_y {
                let dst = self.addr.add((y2 as usize) * stride);
                for x in 0..width {
                    core::ptr::write_volatile(dst.add(x), fill);
                }
                y2 += 1;
            }
        }
    }
}
