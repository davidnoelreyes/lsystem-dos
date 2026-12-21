use alloc::string::String;
use win11_shell::Color;
use super::{Widget, WidgetState, draw_label};
use crate::ui::gfx::{Rect, Canvas};
use crate::ui::events::{UiEvent, MouseButton};

#[derive(Clone, Debug)]
pub struct TextBox {
    pub rect: Rect,
    pub text: String,
    pub cursor: usize,
    pub scroll: usize,
    pub st: WidgetState,
    pub submitted: bool,
}
impl TextBox {
    pub fn new(r:Rect)->Self{ Self{rect:r,text:String::new(),cursor:0,scroll:0,st:WidgetState::new(),submitted:false} }
    pub fn set_text(&mut self, s:&str){ self.text.clear(); self.text.push_str(s); self.cursor=self.text.len(); self.scroll=0; }
    pub fn take_submit(&mut self)->bool{ let s=self.submitted; self.submitted=false; s }
    fn visible_cols(&self)->usize{ ((self.rect.w-12).max(8)/8) as usize }
    fn ensure_cursor_visible(&mut self){
        let v=self.visible_cols();
        if self.cursor < self.scroll { self.scroll = self.cursor; }
        if self.cursor > self.scroll + v { self.scroll = self.cursor.saturating_sub(v); }
    }
    pub fn insert_char(&mut self, ch:u8){
        if ch < 0x20 || ch > 0x7E { return; }
        if self.text.len() >= 255 { return; }
        let i = self.cursor.min(self.text.len());
        self.text.insert(i, ch as char);
        self.cursor = i+1;
        self.ensure_cursor_visible();
    }
    pub fn backspace(&mut self){
        if self.cursor==0 || self.text.is_empty() { return; }
        let i=self.cursor-1;
        self.text.remove(i);
        self.cursor=i;
        self.ensure_cursor_visible();
    }
    pub fn delete(&mut self){
        if self.cursor >= self.text.len() { return; }
        self.text.remove(self.cursor);
    }
}
impl Widget for TextBox {
    fn rect(&self)->Rect{ self.rect }
    fn set_rect(&mut self,r:Rect){ self.rect=r; }
    fn state(&self)->&WidgetState{ &self.st }
    fn state_mut(&mut self)->&mut WidgetState{ &mut self.st }
    fn draw(&mut self, cv:&mut Canvas){
        if !self.st.visible { return; }
        let bg = Color::rgb(0xFB,0xFC,0xFE);
        cv.fill_rect(self.rect, bg);
        cv.stroke_rect(self.rect, if self.st.focused { Color::rgb(0x2E,0x7D,0xD6) } else { Color::rgb(0x90,0x98,0xA4) });
        let v=self.visible_cols();
        let end=(self.scroll+v).min(self.text.len());
        let s = if self.scroll < end { &self.text[self.scroll..end] } else { "" };
        draw_label(cv, self.rect.x+6, self.rect.y + (self.rect.h-16)/2, s, Color::rgb(0x10,0x10,0x10));
        if self.st.focused {
            let cx = self.rect.x + 6 + ((self.cursor.saturating_sub(self.scroll)) as i32)*8;
            cv.fill_rect(Rect::new(cx, self.rect.y+4, 1, (self.rect.h-8).max(1)), Color::rgb(0x10,0x10,0x10));
        }
        self.st.dirty=false;
    }
    fn handle_event(&mut self, ev:&UiEvent)->bool{
        if !self.st.visible || !self.st.enabled { return false; }
        match *ev {
            UiEvent::MouseDown{x,y,button:MouseButton::Left} => {
                let inside=self.rect.contains(x,y); self.st.focused=inside; if inside {
                    let col = ((x - (self.rect.x+6)).max(0)/8) as usize;
                    self.cursor = (self.scroll + col).min(self.text.len());
                    return true;
                }
                false
            }
            UiEvent::KeyDown{scancode, ch} if self.st.focused => {
                match scancode {
                    0x0E => { self.backspace(); true }
                    0x53 => { self.delete(); true }
                    0x4B => { if self.cursor>0 { self.cursor-=1; self.ensure_cursor_visible(); } true }
                    0x4D => { if self.cursor<self.text.len(){ self.cursor+=1; self.ensure_cursor_visible(); } true }
                    0x47 => { self.cursor=0; self.ensure_cursor_visible(); true }
                    0x4F => { self.cursor=self.text.len(); self.ensure_cursor_visible(); true }
                    0x1C => { self.submitted=true; true }
                    _ => { if let Some(c)=ch { self.insert_char(c); return true; } false }
                }
            }
            _ => false
        }
    }
}
