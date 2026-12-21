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

pub unsafe fn draw_window_frame(buf:&mut OzoneBuffer, g:&WindowGeom, title:&str, focused:bool) {
    let (x,y,w,h) = (g.x,g.y,g.w,g.h);
    // sombra
    grfx2::rectfill_alpha(buf, x+6, y+8, w, h, rgb(0,0,0), 70);
    // cuerpo
    grfx2::rectfill(buf, x,y,w,h, rgb(0xEC,0xEE,0xF1));
    // barra de titulo oZone (degradado)
    let (c1,c2) = if focused { (rgb(0x14,0x50,0x96), rgb(0x2E,0x6E,0xB8)) } else { (rgb(0x6E,0x73,0x78), rgb(0x90,0x95,0x9A)) };
    grfx2::gradient_v(buf, x+1,y+1,w-2,28, c1,c2);
    // borde 3D
    let border = if focused { rgb(0x1A,0x4F,0x8A) } else { rgb(0x70,0x70,0x70) };
    grfx2::rect(buf, x,y,w,h, border);
    // botones
    let cb=g.close_rect(); let mb=g.max_rect(); let nb=g.min_rect();
    grfx2::rectfill(buf, cb.x,cb.y,cb.w,cb.h, rgb(0xC4,0x2B,0x1C));
    grfx2::rect3d(buf, cb.x,cb.y,cb.w,cb.h, rgb(0xFF,0x90,0x90), rgb(0x80,0x10,0x10));
    grfx2::rectfill(buf, mb.x,mb.y,mb.w,mb.h, rgb(0xD8,0xDC,0xE2));
    grfx2::rect3d(buf, mb.x,mb.y,mb.w,mb.h, rgb(0xFF,0xFF,0xFF), rgb(0x80,0x80,0x80));
    grfx2::rectfill(buf, nb.x,nb.y,nb.w,nb.h, rgb(0xD8,0xDC,0xE2));
    grfx2::rect3d(buf, nb.x,nb.y,nb.w,nb.h, rgb(0xFF,0xFF,0xFF), rgb(0x80,0x80,0x80));
    // titulo (simple: dibuja puntos por texto usando un renderer externo; aqui solo deja fondo listo)
    let _ = title;
    // separador cliente
    grfx2::hline(buf, x+1, x+w-2, y+29, rgb(0xA0,0xA8,0xB0));
}
