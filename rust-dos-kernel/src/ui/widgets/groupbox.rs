//! GroupBox widget (port de gui/src/xlib/groupbox).
use super::{Widget, WidgetState, draw_label};
use super::super::gfx::{Rect, Canvas};
use super::super::events::UiEvent;
use alloc::string::String;
use win11_shell::Color;

pub struct GroupBox {
    pub rect: Rect,
    pub state: WidgetState,
    pub title: String,
}
impl GroupBox {
    pub fn new(rect:Rect, title:&str)->Self{ Self{rect,state:WidgetState::new(),title:String::from(title)} }
}
impl Widget for GroupBox {
    fn rect(&self)->Rect{self.rect}
    fn set_rect(&mut self,r:Rect){self.rect=r;}
    fn state(&self)->&WidgetState{&self.state}
    fn state_mut(&mut self)->&mut WidgetState{&mut self.state}
    fn draw(&mut self, cv:&mut Canvas){
        if !self.state.visible { return; }
        let border = Color::rgb(0x88,0x96,0xA8);
        let bg = Color::rgb(0,0,0); // transparent-ish; caller draws bg
        let _ = bg;
        // frame
        cv.fill_rect(Rect::new(self.rect.x, self.rect.y+8, self.rect.w, 1), border);
        cv.fill_rect(Rect::new(self.rect.x, self.rect.bottom()-1, self.rect.w, 1), border);
        cv.fill_rect(Rect::new(self.rect.x, self.rect.y+8, 1, self.rect.h-8), border);
        cv.fill_rect(Rect::new(self.rect.right()-1, self.rect.y+8, 1, self.rect.h-8), border);
        // title label
        let tw = (self.title.len() as i32)*8 + 8;
        cv.fill_rect(Rect::new(self.rect.x+10, self.rect.y, tw, 16), Color::rgb(0xF3,0xF3,0xF3));
        draw_label(cv, self.rect.x+14, self.rect.y, &self.title, Color::rgb(0x20,0x20,0x20));
        self.state.dirty=false;
    }
    fn handle_event(&mut self,_ev:&UiEvent)->bool{false}
}
