//! Slider widget (port de gui/src/xlib/slider).
use super::{Widget, WidgetState};
use super::super::gfx::{Rect, Canvas};
use super::super::events::UiEvent;
use win11_shell::Color;

pub struct Slider {
    pub rect: Rect,
    pub state: WidgetState,
    pub min: i32,
    pub max: i32,
    pub value: i32,
}
impl Slider {
    pub fn new(rect:Rect, min:i32,max:i32,value:i32)->Self{
        Self{rect,state:WidgetState::new(),min,max,value:value.clamp(min,max)}
    }
    fn knob_x(&self)->i32{
        if self.max<=self.min { return self.rect.x; }
        let range = (self.rect.w-14).max(1);
        self.rect.x + ((self.value-self.min) * range) / (self.max-self.min)
    }
}
impl Widget for Slider {
    fn rect(&self)->Rect{self.rect}
    fn set_rect(&mut self,r:Rect){self.rect=r;}
    fn state(&self)->&WidgetState{&self.state}
    fn state_mut(&mut self)->&mut WidgetState{&mut self.state}
    fn draw(&mut self, cv:&mut Canvas){
        if !self.state.visible { return; }
        let track_y = self.rect.y + self.rect.h/2 - 2;
        cv.fill_rect(Rect::new(self.rect.x, track_y, self.rect.w, 4), Color::rgb(0xC8,0xCC,0xD2));
        let kx = self.knob_x();
        cv.fill_rect(Rect::new(kx, self.rect.y+2, 14, (self.rect.h-4).max(10)), Color::rgb(0x00,0x78,0xD4));
        self.state.dirty=false;
    }
    fn handle_event(&mut self, ev:&UiEvent)->bool{
        if !self.state.enabled { return false; }
        match ev {
            UiEvent::MouseDown{x,y, ..} if self.rect.contains(*x,*y) => {
                let rel = (*x - self.rect.x).clamp(0, self.rect.w);
                let range = (self.rect.w).max(1);
                self.value = self.min + (rel * (self.max-self.min)) / range;
                self.state.dirty=true; true
            }
            _ => false
        }
    }
}
