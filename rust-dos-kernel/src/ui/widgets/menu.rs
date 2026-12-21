use alloc::string::String;
use alloc::vec::Vec;
use win11_shell::Color;
use super::{Widget, WidgetState, draw_label};
use crate::ui::gfx::{Rect, Canvas};
use crate::ui::events::{UiEvent, MouseButton};

#[derive(Clone, Debug)]
pub struct MenuItem { pub label:String, pub id:u16, pub enabled:bool }
#[derive(Clone, Debug)]
pub struct ContextMenu {
    pub rect: Rect,
    pub items: Vec<MenuItem>,
    pub st: WidgetState,
    pub selected: Option<usize>,
    pub activated: Option<u16>,
}
impl ContextMenu {
    pub fn new()->Self{ Self{rect:Rect::new(0,0,180,10),items:Vec::new(),st:WidgetState{visible:false,..WidgetState::new()},selected:None,activated:None} }
    pub fn open(&mut self, x:i32,y:i32, items:Vec<MenuItem>){
        let h = (items.len() as i32)*24 + 8;
        self.rect = Rect::new(x,y,200,h.max(24)); self.items=items; self.st.visible=true; self.selected=None;
    }
    pub fn close(&mut self){ self.st.visible=false; self.selected=None; }
    pub fn take_activated(&mut self)->Option<u16>{ self.activated.take() }
}
impl Widget for ContextMenu {
    fn rect(&self)->Rect{ self.rect }
    fn set_rect(&mut self,r:Rect){ self.rect=r; }
    fn state(&self)->&WidgetState{ &self.st }
    fn state_mut(&mut self)->&mut WidgetState{ &mut self.st }
    fn draw(&mut self, cv:&mut Canvas){
        if !self.st.visible { return; }
        cv.fill_rect_alpha(self.rect, Color::rgb(0x2A,0x2F,0x38), 240);
        cv.stroke_rect(self.rect, Color::rgb(0x80,0x90,0xA0));
        for (i,it) in self.items.iter().enumerate() {
            let r=Rect::new(self.rect.x+2, self.rect.y+4 + (i as i32)*24, self.rect.w-4, 22);
            if self.selected==Some(i) { cv.fill_rect(r, Color::rgb(0x3A,0x6A,0xA0)); }
            let fg = if it.enabled { Color::rgb(0xF2,0xF4,0xF8) } else { Color::rgb(0x88,0x90,0x98) };
            draw_label(cv, r.x+8, r.y+3, &it.label, fg);
        }
    }
    fn handle_event(&mut self, ev:&UiEvent)->bool{
        if !self.st.visible { return false; }
        match *ev {
            UiEvent::MouseMove{x,y} => {
                if !self.rect.contains(x,y) { self.selected=None; return false; }
                let idx=((y - (self.rect.y+4))/24) as i32;
                if idx>=0 && (idx as usize) < self.items.len() { self.selected=Some(idx as usize); }
                true
            }
            UiEvent::MouseDown{x,y,button:MouseButton::Left} => {
                if !self.rect.contains(x,y) { self.close(); return false; }
                let idx=((y - (self.rect.y+4))/24) as i32;
                if idx>=0 && (idx as usize) < self.items.len() && self.items[idx as usize].enabled {
                    self.activated=Some(self.items[idx as usize].id);
                    self.close();
                    return true;
                }
                true
            }
            UiEvent::MouseDown{button:MouseButton::Right,..} => { self.close(); false }
            _=>false
        }
    }
}
