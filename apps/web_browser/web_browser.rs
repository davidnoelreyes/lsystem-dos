#![no_std]

extern crate alloc;
use alloc::format;
use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;

pub const VIEW_W: usize = 624;
pub const VIEW_H: usize = 380;
pub const FRAME_BYTES: usize = VIEW_W * VIEW_H;

/// Interfaz mínima que tu pila TCP/IP de L-SYSTEM DOS debe implementar
pub trait TcpStreamOps {
    fn send_bytes(&mut self, data: &[u8]) -> Result<(), ()>;
    fn recv_exact(&mut self, buf: &mut [u8]) -> Result<(), ()>;
}

/// Convierte un píxel RGB332 (1 byte) a ARGB8888 (u32) para el framebuffer de L-SYSTEM DOS
#[inline(always)]
pub fn rgb332_to_argb(px: u8) -> u32 {
    let r = (((px >> 5) & 0x07) as u32 * 255) / 7;
    let g = (((px >> 2) & 0x07) as u32 * 255) / 7;
    let b = ((px & 0x03) as u32 * 255) / 3;
    0xFF00_0000 | (r << 16) | (g << 8) | b
}

pub struct WebBrowserApp {
    pub x: i32,
    pub y: i32,
    pub width: i32,
    pub height: i32,
    pub url_input: String,
    pub url_focused: bool,
    pub status_text: String,
    pub frame_rgb332: Vec<u8>,
    pub loading: bool,
}

impl WebBrowserApp {
    pub fn new(x: i32, y: i32) -> Self {
        Self {
            x,
            y,
            width: 640,
            height: 452,
            url_input: String::from("https://google.com"),
            url_focused: false,
            status_text: String::from("Listo - Conectado al motor web"),
            frame_rgb332: vec![0xFF; FRAME_BYTES], // Fondo blanco inicial
            loading: false,
        }
    }

    /// Solicita navegar a una URL y actualiza el framebuffer interno
    pub fn navigate<S: TcpStreamOps>(&mut self, sock: &mut S, url: &str) {
        self.url_input = String::from(url);
        self.loading = true;
        self.status_text = format!("Cargando {}...", url);

        let cmd = format!("GOTO {}\n", url);
        if sock.send_bytes(cmd.as_bytes()).is_ok() {
            if sock.recv_exact(&mut self.frame_rgb332).is_ok() {
                self.status_text = format!("Listo: {}", url);
            } else {
                self.status_text = String::from("Error al recibir frame de red");
            }
        } else {
            self.status_text = String::from("Error: sin conexion con dos-web-bridge (10.0.2.2:9090)");
        }
        self.loading = false;
    }

    /// Maneja clic izquierdo del ratón en coordenadas globales de pantalla
    pub fn on_mouse_click<S: TcpStreamOps>(&mut self, sock: &mut S, mx: i32, my: i32) {
        let rel_x = mx - self.x;
        let rel_y = my - self.y;

        if rel_x < 0 || rel_y < 0 || rel_x >= self.width || rel_y >= self.height {
            self.url_focused = false;
            return;
        }

        // Botón Recargar [R] (x: 42..68, y: 34..58)
        if (42..=68).contains(&rel_x) && (34..=58).contains(&rel_y) {
            let current = self.url_input.clone();
            self.navigate(sock, &current);
            return;
        }

        // Botón Inicio [H] (x: 74..100, y: 34..58)
        if (74..=100).contains(&rel_x) && (34..=58).contains(&rel_y) {
            self.navigate(sock, "https://google.com");
            return;
        }

        // Caja de texto URL (x: 108..572, y: 34..58)
        if (108..=572).contains(&rel_x) && (34..=58).contains(&rel_y) {
            self.url_focused = true;
            return;
        }

        // Botón IR (x: 578..632, y: 34..58)
        if (578..=632).contains(&rel_x) && (34..=58).contains(&rel_y) {
            self.url_focused = false;
            let target = self.url_input.clone();
            self.navigate(sock, &target);
            return;
        }

        self.url_focused = false;

        // Clic dentro del área web renderizada (x: 8..632, y: 66..446)
        let view_x = rel_x - 8;
        let view_y = rel_y - 66;
        if view_x >= 0 && view_x < VIEW_W as i32 && view_y >= 0 && view_y < VIEW_H as i32 {
            let cmd = format!("CLICK {} {}\n", view_x, view_y);
            if sock.send_bytes(cmd.as_bytes()).is_ok() {
                let _ = sock.recv_exact(&mut self.frame_rgb332);
            }
        }
    }

    /// Maneja entrada de teclado ASCII
    pub fn on_key_char<S: TcpStreamOps>(&mut self, sock: &mut S, ch: char) {
        if self.url_focused {
            match ch {
                '\n' | '\r' => {
                    self.url_focused = false;
                    let target = self.url_input.clone();
                    self.navigate(sock, &target);
                }
                '\x08' => {
                    self.url_input.pop();
                }
                c if c.is_ascii() && !c.is_control() => {
                    if self.url_input.len() < 120 {
                        self.url_input.push(c);
                    }
                }
                _ => {}
            }
        } else if ch.is_ascii() && !ch.is_control() {
            // Envía texto directamente a un campo de búsqueda web enfocado (ej. barra de Google)
            let cmd = format!("TYPE {}\n", ch);
            if sock.send_bytes(cmd.as_bytes()).is_ok() {
                let _ = sock.send_bytes(b"FRAME\n");
                let _ = sock.recv_exact(&mut self.frame_rgb332);
            }
        }
    }

    /// Dibuja la ventana completa en el framebuffer ARGB32 de L-SYSTEM DOS
    pub fn render_to_framebuffer(&self, fb: &mut [u32], fb_stride: usize) {
        let win_bg = 0xFFF3_F3F3;
        let title_bg = 0xFFE5_EAF0;
        let border = 0xFFBF_C7D0;
        let accent = 0xFF00_67C0; // Azul estilo Windows 11

        // Marco y fondo de ventana estilo Win11
        self.fill_rect(fb, fb_stride, self.x, self.y, self.width, self.height, win_bg);
        self.fill_rect(fb, fb_stride, self.x, self.y, self.width, 28, title_bg);
        self.draw_rect(fb, fb_stride, self.x, self.y, self.width, self.height, border);

        // Botones de navegación (<, R, H)
        self.fill_rect(fb, fb_stride, self.x + 10, self.y + 34, 26, 24, 0xFFFF_FFFF);
        self.draw_rect(fb, fb_stride, self.x + 10, self.y + 34, 26, 24, border);

        self.fill_rect(fb, fb_stride, self.x + 42, self.y + 34, 26, 24, 0xFFFF_FFFF);
        self.draw_rect(fb, fb_stride, self.x + 42, self.y + 34, 26, 24, border);

        self.fill_rect(fb, fb_stride, self.x + 74, self.y + 34, 26, 24, 0xFFFF_FFFF);
        self.draw_rect(fb, fb_stride, self.x + 74, self.y + 34, 26, 24, border);

        // Barra de direcciones URL
        let url_border = if self.url_focused { accent } else { border };
        self.fill_rect(fb, fb_stride, self.x + 108, self.y + 34, 464, 24, 0xFFFF_FFFF);
        self.draw_rect(fb, fb_stride, self.x + 108, self.y + 34, 464, 24, url_border);

        // Botón IR
        self.fill_rect(fb, fb_stride, self.x + 578, self.y + 34, 54, 24, accent);

        // Blit rápido del viewport web (624x380) convertido desde RGB332
        let dst_x0 = (self.x + 8).max(0) as usize;
        let dst_y0 = (self.y + 66).max(0) as usize;

        for row in 0..VIEW_H {
            let fb_y = dst_y0 + row;
            let row_offset = fb_y * fb_stride;
            let src_offset = row * VIEW_W;
            if row_offset + dst_x0 + VIEW_W >= fb.len() {
                break;
            }
            for col in 0..VIEW_W {
                let px = self.frame_rgb332[src_offset + col];
                fb[row_offset + dst_x0 + col] = rgb332_to_argb(px);
            }
        }
    }

    fn fill_rect(&self, fb: &mut [u32], stride: usize, x: i32, y: i32, w: i32, h: i32, color: u32) {
        for dy in 0..h {
            let py = y + dy;
            if py < 0 { continue; }
            let row_start = (py as usize) * stride;
            for dx in 0..w {
                let px = x + dx;
                if px < 0 { continue; }
                let idx = row_start + (px as usize);
                if idx < fb.len() {
                    fb[idx] = color;
                }
            }
        }
    }

    fn draw_rect(&self, fb: &mut [u32], stride: usize, x: i32, y: i32, w: i32, h: i32, color: u32) {
        self.fill_rect(fb, stride, x, y, w, 1, color);
        self.fill_rect(fb, stride, x, y + h - 1, w, 1, color);
        self.fill_rect(fb, stride, x, y, 1, h, color);
        self.fill_rect(fb, stride, x + w - 1, y, 1, h, color);
    }
}
