//! Window frame helpers (port conceptual de gui/src/xlib/window).
use super::super::gfx::{Rect, Canvas};
use super::super::wm::WindowGeom;
use super::draw_label;
use win11_shell::Color;

pub struct WindowFrame {
    pub geom: WindowGeom,
    pub title: alloc::string::String,
    pub active: bool,
}
impl WindowFrame {
    pub fn new(title:&str, rect:Rect)->Self{
        Self{geom:WindowGeom::new(rect), title:alloc::string::String::from(title), active:true}
    }
    pub fn draw(&self, cv:&mut Canvas){
        let r=self.geom.current;
        let border = if self.active { Color::rgb(0x00,0x78,0xD4) } else { Color::rgb(0x88,0x88,0x88) };
        cv.fill_rect(r, Color::rgb(0xF3,0xF3,0xF3));
        cv.fill_rect(Rect::new(r.x,r.y,r.w,36), border);
        // buttons
        let cb=self.geom.close_btn(); let mb=self.geom.max_btn(); let nb=self.geom.min_btn();
        cv.fill_rect(nb, Color::rgb(0xCC,0xDD,0xEE));
        cv.fill_rect(mb, Color::rgb(0xCC,0xDD,0xEE));
        cv.fill_rect(cb, Color::rgb(0xC4,0x2B,0x1C));
        draw_label(cv, nb.x+12, nb.y+6, "_", Color::rgb(255,255,255));
        draw_label(cv, mb.x+12, mb.y+6, "O", Color::rgb(255,255,255));
        draw_label(cv, cb.x+12, cb.y+6, "X", Color::rgb(255,255,255));
        draw_label(cv, r.x+10, r.y+10, &self.title, Color::rgb(255,255,255));
        // border
        // top/bottom/left/right
        cv.fill_rect(Rect::new(r.x,r.bottom()-1,r.w,1), border);
        cv.fill_rect(Rect::new(r.x,r.y,1,r.h), border);
        cv.fill_rect(Rect::new(r.right()-1,r.y,1,r.h), border);
    }
}
