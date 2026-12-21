//! Toolbar widget (port de gui/src/xlib/toolbar).
use super::{Widget, WidgetState, draw_label};
use super::super::gfx::{Rect, Canvas};
use super::super::events::UiEvent;
use alloc::string::String;
use alloc::vec::Vec;
use win11_shell::Color;

#[derive(Clone)]
pub struct ToolButton { pub label:String, pub id:u16, pub rect:Rect, pub enabled:bool }
pub struct ToolBar {
    pub rect: Rect,
    pub state: WidgetState,
    pub items: Vec<ToolButton>,
}
impl ToolBar {
    pub fn new(rect:Rect)->Self{ Self{rect,state:WidgetState::new(),items:Vec::new()} }
    pub fn add(&mut self, label:&str, id:u16){
        let x = self.rect.x + 4 + (self.items.len() as i32)*92;
        self.items.push(ToolButton{label:String::from(label),id,rect:Rect::new(x,self.rect.y+4,88,self.rect.h-8),enabled:true});
    }
    pub fn hit(&self, pos:(i32,i32))->Option<u16>{ self.items.iter().find(|b| b.enabled && b.rect.contains(pos.0,pos.1)).map(|b| b.id) }
}
impl Widget for ToolBar {
    fn rect(&self)->Rect{self.rect}
    fn set_rect(&mut self,r:Rect){self.rect=r;}
    fn state(&self)->&WidgetState{&self.state}
    fn state_mut(&mut self)->&mut WidgetState{&mut self.state}
    fn draw(&mut self, cv:&mut Canvas){
        if !self.state.visible { return; }
        cv.fill_rect(self.rect, Color::rgb(0xF3,0xF4,0xF6));
        cv.fill_rect(Rect::new(self.rect.x, self.rect.bottom()-1, self.rect.w,1), Color::rgb(0xD0,0xD4,0xDA));
        for b in &self.items {
            let bg = if b.enabled { Color::rgb(0xE8,0xEA,0xEE) } else { Color::rgb(0xDD,0xDD,0xDD) };
            cv.fill_rect(b.rect, bg);
            draw_label(cv, b.rect.x+8, b.rect.y+6, &b.label, Color::rgb(0x20,0x20,0x20));
        }
        self.state.dirty=false;
    }
    fn handle_event(&mut self, _ev:&UiEvent)->bool{ false }
}
