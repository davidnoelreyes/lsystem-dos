#![allow(dead_code)]
use crate::screen::{OzoneBuffer, TRect, rgb};
use crate::grfx2;
extern crate alloc;
use alloc::string::String;
use alloc::vec::Vec;

#[derive(Clone, Debug)]
pub struct ListItem { pub text: String, pub is_dir: bool, pub size: u32 }
pub struct TListView {
    pub rect: TRect,
    pub items: Vec<ListItem>,
    pub selected: Option<usize>,
    pub scroll: usize,
    pub row_h: i32,
}
impl TListView {
    pub fn new(x:i32,y:i32,w:i32,h:i32)->Self{ Self{rect:TRect::new(x,y,w,h),items:Vec::new(),selected:None,scroll:0,row_h:20} }
    pub fn visible_rows(&self)->usize{ ((self.rect.h-2)/self.row_h).max(1) as usize }
    pub fn hit_test(&self, x:i32,y:i32)->Option<usize>{
        if !self.rect.contains(x,y) { return None; }
        let row = ((y - self.rect.y - 2) / self.row_h) as usize;
        let idx = self.scroll + row;
        if idx < self.items.len() { Some(idx) } else { None }
    }
    pub fn on_click(&mut self, x:i32,y:i32)->Option<usize>{
        let idx = self.hit_test(x,y);
        if idx.is_some() { self.selected = idx; }
        idx
    }
    pub fn on_double_click(&mut self, x:i32,y:i32)->Option<usize>{ self.hit_test(x,y) }
    pub fn scroll_up(&mut self){ if self.scroll>0 { self.scroll-=1; } }
    pub fn scroll_down(&mut self){ let max=self.items.len().saturating_sub(self.visible_rows()); if self.scroll<max { self.scroll+=1; } }
    pub unsafe fn draw(&self, buf:&mut OzoneBuffer){
        grfx2::rectfill(buf, self.rect.x, self.rect.y, self.rect.w, self.rect.h, rgb(0xFF,0xFF,0xFF));
        grfx2::rect3d(buf, self.rect.x, self.rect.y, self.rect.w, self.rect.h, rgb(0x80,0x80,0x80), rgb(0xE0,0xE0,0xE0));
        let rows = self.visible_rows();
        let mut i=0usize;
        while i < rows {
            let idx = self.scroll + i;
            if idx >= self.items.len() { break; }
            let y = self.rect.y + 2 + (i as i32)*self.row_h;
            let bg = if Some(idx)==self.selected { rgb(0x2E,0x6E,0xB8) } else { rgb(0xFF,0xFF,0xFF) };
            grfx2::rectfill(buf, self.rect.x+2, y, self.rect.w-4, self.row_h, bg);
            let _ = &self.items[idx];
            i+=1;
        }
    }
}
