//! Consola de texto sobre framebuffer VESA/VBE con eco simultaneo en COM1.

use crate::arch::serial::SerialPort;
use crate::drivers::fb::Framebuffer;
use crate::font::{GLYPH_HEIGHT, GLYPH_WIDTH};
use core::fmt;
use win11_shell::Color;

const MARGIN_X: u32 = 24;
const MARGIN_Y: u32 = 24;

pub struct Console {
    fb: Framebuffer,
    serial: SerialPort,
    cols: u32,
    rows: u32,
    col: u32,
    row: u32,
    fg: Color,
    bg: Color,
    draw_fb: bool,
}

impl Console {
    pub fn new(fb: Framebuffer, serial: SerialPort) -> Self {
        let bg = Color::rgb(0x0B, 0x12, 0x20);
        let fg = Color::rgb(0xE6, 0xED, 0xF3);
        let cols = ((fb.width().saturating_sub(MARGIN_X * 2)) / GLYPH_WIDTH).max(10);
        let rows = ((fb.height().saturating_sub(MARGIN_Y * 2)) / GLYPH_HEIGHT).max(4);
        Self {
            fb,
            serial,
            cols,
            rows,
            col: 0,
            row: 0,
            fg,
            bg,
            draw_fb: true,
        }
    }

    pub fn framebuffer(&self) -> &Framebuffer {
        &self.fb
    }

    pub fn framebuffer_mut(&mut self) -> &mut Framebuffer {
        &mut self.fb
    }

    pub fn set_draw_fb(&mut self, enabled: bool) {
        self.draw_fb = enabled;
    }

    pub fn into_framebuffer(self) -> Framebuffer {
        self.fb
    }

    pub fn set_fg(&mut self, color: Color) {
        self.fg = color;
    }

    pub fn set_bg(&mut self, color: Color) {
        self.bg = color;
    }

    pub fn reset_colors(&mut self) {
        self.fg = Color::rgb(0xE6, 0xED, 0xF3);
        self.bg = Color::rgb(0x0B, 0x12, 0x20);
    }

    /// Escribe un byte en pantalla y en COM1 (usado por INT 21h/02h,06h,0Eh).
    pub fn put_byte(&mut self, byte: u8) {
        Self::put_byte_inner(self, byte);
    }

    /// Escribe un bloque ASCII en pantalla y en COM1 (INT 21h/09h).
    pub fn write_bytes(&mut self, bytes: &[u8]) {
        for &b in bytes {
            Self::put_byte_inner(self, b);
        }
    }

    fn put_byte_inner(&mut self, byte: u8) {
        match byte {
            b'\n' => {
                self.serial.write_raw(b'\r');
                self.serial.write_raw(b'\n');
                self.newline();
            }
            b'\r' => self.col = 0,
            b'\t' => {
                self.serial.write_raw(b'\t');
                let target = (self.col / 4 + 1) * 4;
                while self.col < target && self.col < self.cols {
                    self.draw_and_advance(b' ');
                }
            }
            0x20..=0x7E => {
                self.serial.write_raw(byte);
                self.draw_and_advance(byte);
            }
            _ => self.serial.write_raw(byte),
        }
    }

    pub fn clear(&mut self) {
        if self.draw_fb { self.fb.clear(self.bg); }
        self.col = 0;
        self.row = 0;
    }

    fn line_y(&self, row: u32) -> u32 {
        MARGIN_Y + row * GLYPH_HEIGHT
    }

    fn clear_row(&mut self, row: u32) {
        if !self.draw_fb { return; }
        let y = self.line_y(row);
        self.fb
            .fill_rect(MARGIN_X as i32, y as i32, self.cols * GLYPH_WIDTH, GLYPH_HEIGHT, self.bg);
    }

    fn newline(&mut self) {
        self.col = 0;
        if self.row + 1 >= self.rows {
            if self.draw_fb {
                let first_y = MARGIN_Y;
                let last_y = MARGIN_Y + self.rows * GLYPH_HEIGHT;
                self.fb.scroll_up(first_y, last_y, GLYPH_HEIGHT, self.bg);
            }
            self.row = self.rows - 1;
        } else {
            self.row += 1;
        }
        self.clear_row(self.row);
    }

    fn draw_and_advance(&mut self, byte: u8) {
        if self.draw_fb {
            let x = MARGIN_X + self.col * GLYPH_WIDTH;
            let y = self.line_y(self.row);
            self.fb.draw_glyph(byte, x, y, self.fg, self.bg);
        }
        self.col += 1;
        if self.col >= self.cols {
            self.newline();
        }
    }

}

impl fmt::Write for Console {
    fn write_str(&mut self, s: &str) -> fmt::Result {
        for byte in s.bytes() {
            self.put_byte(byte);
        }
        Ok(())
    }
}
