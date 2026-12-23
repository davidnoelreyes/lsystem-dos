#![allow(dead_code)]
//! Window frame rendering (port de oZone GUI window.c) - implementacion real.
use crate::screen::{OzoneBuffer, TRect, rgb};
use crate::grfx2;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WindowState { Normal, Minimized, Maximized }

#[derive(Clone, Copy, Debug)]
pub struct WindowGeom {
    pub x:i32, pub y:i32, pub w:i32, pub h:i32,
    pub state: WindowState,
    pub restore: TRect,
}
impl WindowGeom {
    pub fn new(x:i32,y:i32,w:i32,h:i32)->Self{ Self{x,y,w,h,state:WindowState::Normal,restore:TRect::new(x,y,w,h)} }
    pub fn rect(&self)->TRect{ TRect::new(self.x,self.y,self.w,self.h) }
    pub fn title_rect(&self)->TRect{ TRect::new(self.x,self.y,self.w,28) }
    pub fn close_rect(&self)->TRect{ TRect::new(self.x+self.w-28, self.y+4, 22, 20) }
    pub fn max_rect(&self)->TRect{ TRect::new(self.x+self.w-52, self.y+4, 22, 20) }
    pub fn min_rect(&self)->TRect{ TRect::new(self.x+self.w-76, self.y+4, 22, 20) }
    pub fn client_rect(&self)->TRect{ TRect::new(self.x+2, self.y+30, (self.w-4).max(0), (self.h-32).max(0)) }
}

/// Rellena una region con esquinas redondeadas de radio r.
unsafe fn round_fill(buf:&mut OzoneBuffer, x:i32, y:i32, w:i32, h:i32, r:i32, color:u32) {
    if w<=0 || h<=0 { return; }
    let r = r.min(w/2).min(h/2);
    grfx2::rectfill(buf, x+r, y, w-2*r, h, color);
    grfx2::rectfill(buf, x, y+r, r, h-2*r, color);
    grfx2::rectfill(buf, x+w-r, y+r, r, h-2*r, color);
    for dy in 0..r { for dx in 0..r {
        if (dx*dx + dy*dy) as i32 <= r*r {
            grfx2::put_pixel(buf, x+r-1-dx, y+r-1-dy, color);
            grfx2::put_pixel(buf, x+w-r+dx, y+r-1-dy, color);
            grfx2::put_pixel(buf, x+r-1-dx, y+h-r+dy, color);
            grfx2::put_pixel(buf, x+w-r+dx, y+h-r+dy, color);
        }
    } }
}

/// Barra de titulo superior redondeada con degradado vertical.
unsafe fn title_bar(buf:&mut OzoneBuffer, x:i32, y:i32, w:i32, h:i32, r:i32, c1:u32, c2:u32) {
    for row in 0..h {
        let t = if h>1 { row as f32 / (h-1) as f32 } else { 0.0 };
        let mix = |a:u32,b:u32| -> u32 {
            let (ar,ag,ab)=(a as u8, (a>>8) as u8, (a>>16) as u8);
            let (br,bg,bb)=(b as u8, (b>>8) as u8, (b>>16) as u8);
            let f=|x:u8,y:u8| ((x as f32)*(1.0-t)+(y as f32)*t) as u8;
            // rgb() empaqueta distinto: usar formato del buffer (BGRA little endian)
            let r=f(ar,br); let g=f(ag,bg); let bl=f(ab,bb);
            (0xFFu32<<24)|((bl as u32)<<16)|((g as u32)<<8)|(r as u32)
        };
        let col = mix(c1,c2);
        // inset por esquina redondeada en las primeras r filas
        let inset = if row < r {
            let dy = r-1-row;
            let mut dx = 0;
            while dx < r && (dx*dx + dy*dy) as i32 > r*r { dx += 1; }
            dx
        } else { 0 };
        grfx2::rectfill(buf, x+inset, y+row, w-2*inset, 1, col);
    }
}

pub unsafe fn draw_window_frame(buf:&mut OzoneBuffer, g:&WindowGeom, title:&str, focused:bool) {
    let (x,y,w,h) = (g.x,g.y,g.w,g.h);
    let r = 6i32;
    // sombra suave
    grfx2::rectfill_alpha(buf, x+7, y+9, w, h, rgb(0,0,0), 60);
    grfx2::rectfill_alpha(buf, x+4, y+5, w, h, rgb(0,0,0), 40);
    // borde exterior
    let border = if focused { rgb(0x2A,0x5A,0x96) } else { rgb(0x9A,0x9E,0xA4) };
    round_fill(buf, x, y, w, h, r, border);
    // cuerpo
    round_fill(buf, x+1, y+1, w-2, h-2, r-1, rgb(0xEC,0xEE,0xF1));
    // barra de titulo con degradado
    let (c1,c2) = if focused { (rgb(0x0F,0x3D,0x74), rgb(0x3A,0x7C,0xC8)) } else { (rgb(0x77,0x7B,0x80), rgb(0x9A,0x9E,0xA4)) };
    title_bar(buf, x+1, y+1, w-2, 27, r-1, c1, c2);
    // botones
    let cb=g.close_rect(); let mb=g.max_rect(); let nb=g.min_rect();
    grfx2::rectfill(buf, cb.x,cb.y,cb.w,cb.h, rgb(0xE8,0x3B,0x2C));
    grfx2::rect(buf, cb.x,cb.y,cb.w,cb.h, rgb(0xB0,0x20,0x18));
    for b in [mb, nb] {
        grfx2::rectfill(buf, b.x,b.y,b.w,b.h, rgb(0xE4,0xE8,0xEE));
        grfx2::rect(buf, b.x,b.y,b.w,b.h, rgb(0xA0,0xA6,0xAE));
    }
    // separador cliente
    grfx2::hline(buf, x+1, x+w-2, y+29, rgb(0xC0,0xC6,0xCE));
    grfx2::hline(buf, x+1, x+w-2, y+30, rgb(0xFF,0xFF,0xFF));
    let _ = title;
}
