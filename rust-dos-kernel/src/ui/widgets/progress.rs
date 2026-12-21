use win11_shell::Color;
use super::{Widget, WidgetState};
use crate::ui::gfx::{Rect, Canvas};
use crate::ui::events::UiEvent;

#[derive(Clone, Debug)]
pub struct ProgressBar { pub rect:Rect, pub value:i32, pub max:i32, pub st:WidgetState }
impl ProgressBar {
    pub fn new(r:Rect,max:i32)->Self{ Self{rect:r,value:0,max:max.max(1),st:WidgetState::new()} }
    pub fn set(&mut self,v:i32){ self.value=v.clamp(0,self.max); }
}
impl Widget for ProgressBar {
    fn rect(&self)->Rect{ self.rect } fn set_rect(&mut self,r:Rect){ self.rect=r; }
    fn state(&self)->&WidgetState{ &self.st } fn state_mut(&mut self)->&mut WidgetState{ &mut self.st }
    fn draw(&mut self, cv:&mut Canvas){
        if !self.st.visible { return; }
        cv.fill_rect(self.rect, Color::rgb(0xD8,0xDE,0xE6));
        let w = (self.rect.w * self.value) / self.max.max(1);
        cv.fill_rect(Rect::new(self.rect.x,self.rect.y,w.max(0),self.rect.h), Color::rgb(0x3A,0xA0,0x5A));
        cv.stroke_rect(self.rect, Color::rgb(0x70,0x78,0x84));
    }
    fn handle_event(&mut self,_:&UiEvent)->bool{ false }
}
