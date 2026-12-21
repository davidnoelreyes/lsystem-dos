//! Label widget (port de gui/src/xlib/label).
use super::{Widget, WidgetState, draw_label};
use super::super::gfx::{Rect, Canvas};
use super::super::events::UiEvent;
use alloc::string::String;
use win11_shell::Color;

pub struct Label {
    pub rect: Rect,
    pub state: WidgetState,
    pub text: String,
    pub fg: Color,
}
impl Label {
    pub fn new(rect:Rect, text:&str, fg:Color)->Self{
        Self{rect,state:WidgetState::new(),text:String::from(text),fg}
    }
}
impl Widget for Label {
    fn rect(&self)->Rect{self.rect}
    fn set_rect(&mut self,r:Rect){self.rect=r;}
    fn state(&self)->&WidgetState{&self.state}
    fn state_mut(&mut self)->&mut WidgetState{&mut self.state}
    fn draw(&mut self, cv:&mut Canvas){
        if !self.state.visible { return; }
        draw_label(cv, self.rect.x, self.rect.y, &self.text, self.fg);
        self.state.dirty=false;
    }
    fn handle_event(&mut self, _ev:&UiEvent)->bool{ false }
}
