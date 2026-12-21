use alloc::string::String;
use win11_shell::Color;
use super::{Widget, WidgetState, draw_label};
use crate::ui::gfx::{Rect, Canvas};
use crate::ui::events::{UiEvent, MouseButton};

#[derive(Clone, Debug)]
pub struct CheckBox { pub rect:Rect, pub label:String, pub checked:bool, pub st:WidgetState }
impl CheckBox {
    pub fn new(r:Rect,label:&str,checked:bool)->Self{ Self{rect:r,label:String::from(label),checked,st:WidgetState::new()} }
}
impl Widget for CheckBox {
    fn rect(&self)->Rect{ self.rect } fn set_rect(&mut self,r:Rect){ self.rect=r; }
    fn state(&self)->&WidgetState{ &self.st } fn state_mut(&mut self)->&mut WidgetState{ &mut self.st }
    fn draw(&mut self, cv:&mut Canvas){
        if !self.st.visible { return; }
        let boxr = Rect::new(self.rect.x, self.rect.y+2, 16, 16);
        cv.fill_rect(boxr, Color::rgb(0xFA,0xFA,0xFA));
        cv.stroke_rect(boxr, Color::rgb(0x60,0x68,0x70));
        if self.checked { draw_label(cv, boxr.x+3, boxr.y, "X", Color::rgb(0x20,0x80,0x30)); }
        draw_label(cv, self.rect.x+24, self.rect.y+2, &self.label, Color::rgb(0x20,0x20,0x20));
    }
    fn handle_event(&mut self, ev:&UiEvent)->bool{
        match *ev {
            UiEvent::MouseDown{x,y,button:MouseButton::Left} if self.rect.contains(x,y) => { self.checked=!self.checked; true }
            _=>false
        }
    }
}
