#![allow(dead_code)]
use crate::screen::{OzoneBuffer, TRect, rgb};
use crate::grfx2;
extern crate alloc;
use alloc::string::String;

pub struct TTextBox {
    pub rect: TRect,
    pub text: String,
    pub cursor: usize,
    pub focused: bool,
}
impl TTextBox {
    pub fn new(x:i32,y:i32,w:i32,h:i32)->Self{ Self{rect:TRect::new(x,y,w,h),text:String::new(),cursor:0,focused:false} }
    pub fn insert_char(&mut self, ch:char){
        if self.cursor > self.text.len() { self.cursor = self.text.len(); }
        self.text.insert(self.cursor, ch);
        self.cursor += ch.len_utf8();
    }
    pub fn backspace(&mut self){
        if self.cursor == 0 || self.text.is_empty() { return; }
        let mut idx = self.cursor.saturating_sub(1);
        while idx>0 && !self.text.is_char_boundary(idx) { idx-=1; }
        self.text.remove(idx);
        self.cursor = idx;
    }
    pub fn delete(&mut self){
        if self.cursor >= self.text.len() { return; }
        self.text.remove(self.cursor);
    }
    pub fn move_left(&mut self){ if self.cursor>0 { let mut i=self.cursor-1; while i>0 && !self.text.is_char_boundary(i){i-=1;} self.cursor=i; } }
    pub fn move_right(&mut self){ if self.cursor < self.text.len() { let mut i=self.cursor+1; while i<self.text.len() && !self.text.is_char_boundary(i){i+=1;} self.cursor=i.min(self.text.len()); } }
    pub fn home(&mut self){ self.cursor=0; }
    pub fn end(&mut self){ self.cursor=self.text.len(); }
    pub unsafe fn draw(&self, buf:&mut OzoneBuffer){
        grfx2::rectfill(buf, self.rect.x, self.rect.y, self.rect.w, self.rect.h, rgb(0xFF,0xFF,0xFF));
        grfx2::rect3d(buf, self.rect.x, self.rect.y, self.rect.w, self.rect.h, rgb(0x80,0x80,0x80), rgb(0xE0,0xE0,0xE0));
        if self.focused {
            let cx = self.rect.x + 4 + (self.cursor as i32) * 8;
            grfx2::vline(buf, cx, self.rect.y+3, self.rect.y+self.rect.h-4, rgb(0x00,0x00,0x00));
        }
    }
}
