use alloc::string::String;
use alloc::vec::Vec;
use win11_shell::Color;
use super::{Widget, WidgetState, draw_label};
use crate::ui::gfx::{Rect, Canvas};
use crate::ui::events::{UiEvent, MouseButton};

#[derive(Clone, Debug)]
pub struct TabControl {
    pub rect: Rect,
    pub tabs: Vec<String>,
    pub active: usize,
    pub st: WidgetState,
}
impl TabControl {
    pub fn new(r:Rect, tabs:Vec<String>)->Self{ Self{rect:r,tabs,active:0,st:WidgetState::new()} }
    pub fn content_rect(&self)->Rect{ Rect::new(self.rect.x, self.rect.y+28, self.rect.w, (self.rect.h-28).max(0)) }
}
impl Widget for TabControl {
    fn rect(&self)->Rect{ self.rect } fn set_rect(&mut self,r:Rect){ self.rect=r; }
    fn state(&self)->&WidgetState{ &self.st } fn state_mut(&mut self)->&mut WidgetState{ &mut self.st }
    fn draw(&mut self, cv:&mut Canvas){
        if !self.st.visible { return; }
        let mut x=self.rect.x;
        for (i,t) in self.tabs.iter().enumerate() {
            let w=(t.len() as i32)*8 + 20;
            let r=Rect::new(x,self.rect.y,w,28);
            let bg = if i==self.active { Color::rgb(0xF5,0xF7,0xFA) } else { Color::rgb(0xD0,0xD8,0xE2) };
            cv.fill_rect(r,bg); cv.stroke_rect(r, Color::rgb(0x90,0x98,0xA4));
            draw_label(cv, r.x+8, r.y+6, t, Color::rgb(0x10,0x10,0x10));
            x += w+2;
        }
        cv.stroke_rect(self.content_rect(), Color::rgb(0x90,0x98,0xA4));
    }
    fn handle_event(&mut self, ev:&UiEvent)->bool{
        match *ev {
            UiEvent::MouseDown{x,y,button:MouseButton::Left} if y>=self.rect.y && y < self.rect.y+28 => {
                let mut tx=self.rect.x;
                for (i,t) in self.tabs.iter().enumerate() {
                    let w=(t.len() as i32)*8 + 20;
                    let r=Rect::new(tx,self.rect.y,w,28);
                    if r.contains(x,y) { self.active=i; return true; }
                    tx+=w+2;
                }
                false
            }
            _=>false
        }
    }
}
