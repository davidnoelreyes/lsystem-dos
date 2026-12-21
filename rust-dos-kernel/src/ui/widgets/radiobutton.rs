//! RadioButton widget (port de gui/src/xlib/radiobutton).
use super::{Widget, WidgetState, draw_label};
use super::super::gfx::{Rect, Canvas};
use super::super::events::UiEvent;
use alloc::string::String;
use win11_shell::Color;

pub struct RadioButton { pub rect:Rect, pub state:WidgetState, pub label:String, pub selected:bool, pub group:u16 }
impl RadioButton {
    pub fn new(rect:Rect,label:&str,group:u16)->Self{ Self{rect,state:WidgetState::new(),label:String::from(label),selected:false,group} }
}
impl Widget for RadioButton {
    fn rect(&self)->Rect{self.rect} fn set_rect(&mut self,r:Rect){self.rect=r;}
    fn state(&self)->&WidgetState{&self.state} fn state_mut(&mut self)->&mut WidgetState{&mut self.state}
    fn draw(&mut self,cv:&mut Canvas){
        if !self.state.visible { return; }
        let r=Rect::new(self.rect.x,self.rect.y+2,14,14);
        cv.fill_rect(r, Color::rgb(0xFF,0xFF,0xFF));
        cv.fill_rect(Rect::new(r.x,r.y,r.w,1),Color::rgb(0x60,0x60,0x60));
        cv.fill_rect(Rect::new(r.x,r.bottom()-1,r.w,1),Color::rgb(0x60,0x60,0x60));
        cv.fill_rect(Rect::new(r.x,r.y,1,r.h),Color::rgb(0x60,0x60,0x60));
        cv.fill_rect(Rect::new(r.right()-1,r.y,1,r.h),Color::rgb(0x60,0x60,0x60));
        if self.selected { cv.fill_rect(Rect::new(r.x+4,r.y+4,6,6), Color::rgb(0x00,0x78,0xD4)); }
        draw_label(cv, self.rect.x+20, self.rect.y, &self.label, Color::rgb(0x20,0x20,0x20));
        self.state.dirty=false;
    }
    fn handle_event(&mut self, ev:&UiEvent)->bool{
        match ev { UiEvent::MouseDown{x,y,..} if self.rect.contains(*x,*y) => { self.selected=true; self.state.dirty=true; true } _=>false }
    }
}
