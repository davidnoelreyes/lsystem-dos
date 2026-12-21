#![allow(dead_code)]
use crate::screen::{OzoneBuffer, TRect, rgb};
use crate::grfx2;
extern crate alloc;
use alloc::string::String;
use alloc::vec::Vec;

#[derive(Clone)]
pub struct MenuItem { pub label: String, pub id: u16, pub enabled: bool }

pub struct TMenu {
    pub rect: TRect,
    pub items: Vec<MenuItem>,
    pub visible: bool,
    pub hover: Option<usize>,
}
impl TMenu {
    pub fn new(x:i32,y:i32,w:i32)->Self{ Self{rect:TRect::new(x,y,w,0),items:Vec::new(),visible:false,hover:None} }
    pub fn set_items(&mut self, items:Vec<MenuItem>){ self.rect.h = (items.len() as i32)*24 + 4; self.items=items; }
    pub fn item_at(&self, x:i32,y:i32)->Option<u16>{
        if !self.visible || !self.rect.contains(x,y) { return None; }
        let idx = ((y - self.rect.y - 2) / 24) as usize;
        self.items.get(idx).filter(|it| it.enabled).map(|it| it.id)
    }
    pub unsafe fn draw(&self, buf:&mut OzoneBuffer){
        if !self.visible { return; }
        grfx2::rectfill(buf, self.rect.x, self.rect.y, self.rect.w, self.rect.h, rgb(0xF4,0xF4,0xF4));
        grfx2::rect3d(buf, self.rect.x, self.rect.y, self.rect.w, self.rect.h, rgb(0xFF,0xFF,0xFF), rgb(0x80,0x80,0x80));
        let mut i=0usize;
        while i < self.items.len() {
            let y = self.rect.y + 2 + (i as i32)*24;
            let bg = if self.hover == Some(i) { rgb(0x2E,0x6E,0xB8) } else { rgb(0xF4,0xF4,0xF4) };
            grfx2::rectfill(buf, self.rect.x+2, y, self.rect.w-4, 24, bg);
            let _ = &self.items[i].label;
            i+=1;
        }
    }
}
