//! Compositor: dirty-rects + backbuffer opcional.
use alloc::vec::Vec;
use win11_shell::Color;
use crate::drivers::fb::Framebuffer;
use super::gfx::{Rect, DirtyRects, Canvas};

pub struct Compositor {
    pub dirty: DirtyRects,
    back: Vec<u32>,
    pub w: usize,
    pub h: usize,
    pub enabled: bool,
}

impl Compositor {
    pub fn new(w:usize,h:usize)->Self{
        // intenta backbuffer completo; si falla por memoria, se usa modo directo.
        let mut back = Vec::new();
        let enabled = back.try_reserve_exact(w*h).is_ok();
        if enabled { back.resize(w*h, 0); }
        Self{ dirty:DirtyRects::new(), back, w, h, enabled }
    }
    pub fn invalidate_all(&mut self){ self.dirty.clear(); self.dirty.add(Rect::new(0,0,self.w as i32,self.h as i32)); }
    pub fn invalidate(&mut self, r:Rect){ self.dirty.add(r); }
    pub fn begin<'a>(&'a mut self, fb:&'a mut Framebuffer) -> Canvas<'a> {
        // Modo directo: dibujamos sobre fb con clip completo; dirty rects se usan para limitar redibujado desde WM.
        Canvas::new(fb, Rect::new(0,0,self.w as i32,self.h as i32))
    }
    pub fn present(&mut self, _fb:&mut Framebuffer){
        // Si hubiera backbuffer completo, aquí se volcarían dirty rects. En modo seguro (sin alloc grande)
        // el WM dibuja directo pero solo cuando hay dirty rects.
        self.dirty.clear();
    }
    pub fn needs_redraw(&self)->bool{ self.enabled || !self.dirty.is_empty() }
}
