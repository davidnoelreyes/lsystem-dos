use alloc::string::String;
use win11_shell::Color;
use super::{Widget, WidgetState, draw_label};
use crate::ui::gfx::{Rect, Canvas};
use crate::ui::events::{UiEvent, MouseButton};

#[derive(Clone, Debug)]
pub struct Button {
    pub rect: Rect,
    pub text: String,
    pub st: WidgetState,
    pub pressed: bool,
    pub clicked: bool,
}
impl Button {
    pub fn new(r:Rect, text:&str)->Self{ Self{rect:r,text:String::from(text),st:WidgetState::new(),pressed:false,clicked:false} }
    pub fn take_click(&mut self)->bool{ let c=self.clicked; self.clicked=false; c }
}
impl Widget for Button {
    fn rect(&self)->Rect{ self.rect }
    fn set_rect(&mut self,r:Rect){ self.rect=r; }
    fn state(&self)->&WidgetState{ &self.st }
    fn state_mut(&mut self)->&mut WidgetState{ &mut self.st }
    fn draw(&mut self, cv:&mut Canvas){
        if !self.st.visible { return; }
        let bg = if !self.st.enabled { Color::rgb(0x55,0x55,0x55) }
            else if self.pressed { Color::rgb(0x2E,0x7D,0xD6) }
            else if self.st.hovered { Color::rgb(0x5A,0x6A,0x7A) }
            else { Color::rgb(0x45,0x50,0x5C) };
        cv.fill_round_rect_alpha(self.rect, 6, bg, 235);
        cv.stroke_rect(self.rect, Color::rgb(0x90,0xA8,0xC0));
        let tx = self.rect.x + 10;
        let ty = self.rect.y + (self.rect.h-16)/2;
        draw_label(cv, tx, ty, &self.text, Color::rgb(0xF3,0xF5,0xF8));
        self.st.dirty=false;
    }
    fn handle_event(&mut self, ev:&UiEvent)->bool{
        if !self.st.visible || !self.st.enabled { return false; }
        match *ev {
            UiEvent::MouseMove{x,y} => { self.st.hovered = self.rect.contains(x,y); false }
            UiEvent::MouseDown{x,y,button:MouseButton::Left} if self.rect.contains(x,y) => { self.pressed=true; self.st.focused=true; true }
            UiEvent::MouseUp{x,y,button:MouseButton::Left} => {
                let was=self.pressed; self.pressed=false;
                if was && self.rect.contains(x,y) { self.clicked=true; return true; }
                was
            }
            _ => false
        }
    }
}
