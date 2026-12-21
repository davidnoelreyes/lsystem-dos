//! ComboBox widget (port de gui/src/xlib/combobox).
use super::{Widget, WidgetState, draw_label};
use super::super::gfx::{Rect, Canvas};
use super::super::events::UiEvent;
use alloc::string::String;
use alloc::vec::Vec;
use win11_shell::Color;

pub struct ComboBox {
    pub rect: Rect,
    pub state: WidgetState,
    pub items: Vec<String>,
    pub selected: usize,
    pub open: bool,
}
impl ComboBox {
    pub fn new(rect:Rect)->Self{ Self{rect,state:WidgetState::new(),items:Vec::new(),selected:0,open:false} }
    pub fn add(&mut self, s:&str){ self.items.push(String::from(s)); }
    pub fn value(&self)->&str{ self.items.get(self.selected).map(|s|s.as_str()).unwrap_or("") }
}
impl Widget for ComboBox {
    fn rect(&self)->Rect{self.rect} fn set_rect(&mut self,r:Rect){self.rect=r;}
    fn state(&self)->&WidgetState{&self.state} fn state_mut(&mut self)->&mut WidgetState{&mut self.state}
    fn draw(&mut self,cv:&mut Canvas){
        if !self.state.visible { return; }
        cv.fill_rect(self.rect, Color::rgb(0xFF,0xFF,0xFF));
        cv.fill_rect(Rect::new(self.rect.x,self.rect.y,self.rect.w,1),Color::rgb(0x80,0x80,0x80));
        cv.fill_rect(Rect::new(self.rect.x,self.rect.bottom()-1,self.rect.w,1),Color::rgb(0x80,0x80,0x80));
        cv.fill_rect(Rect::new(self.rect.x,self.rect.y,1,self.rect.h),Color::rgb(0x80,0x80,0x80));
        cv.fill_rect(Rect::new(self.rect.right()-1,self.rect.y,1,self.rect.h),Color::rgb(0x80,0x80,0x80));
        let txt = self.value();
        draw_label(cv,self.rect.x+6,self.rect.y+4,txt,Color::rgb(0x20,0x20,0x20));
        // arrow
        let ax=self.rect.right()-18; let ay=self.rect.y + self.rect.h/2;
        cv.fill_rect(Rect::new(ax,ay-2,8,1),Color::rgb(0x40,0x40,0x40));
        cv.fill_rect(Rect::new(ax+1,ay-1,6,1),Color::rgb(0x40,0x40,0x40));
        cv.fill_rect(Rect::new(ax+2,ay,4,1),Color::rgb(0x40,0x40,0x40));
        cv.fill_rect(Rect::new(ax+3,ay+1,2,1),Color::rgb(0x40,0x40,0x40));
        if self.open {
            for (i,it) in self.items.iter().enumerate().take(8) {
                let rr=Rect::new(self.rect.x, self.rect.bottom()+(i as i32)*20, self.rect.w, 20);
                let bg = if i==self.selected { Color::rgb(0xCC,0xE4,0xF7) } else { Color::rgb(255,255,255) };
                cv.fill_rect(rr,bg);
                draw_label(cv, rr.x+6, rr.y+2, it, Color::rgb(0x20,0x20,0x20));
            }
        }
        self.state.dirty=false;
    }
    fn handle_event(&mut self, ev:&UiEvent)->bool{
        match ev {
            UiEvent::MouseDown{x,y,..} if self.rect.contains(*x,*y) => { self.open=!self.open; self.state.dirty=true; true }
            UiEvent::MouseDown{x,y,..} if self.open => {
                for (i,_) in self.items.iter().enumerate().take(8) {
                    let rr=Rect::new(self.rect.x, self.rect.bottom()+(i as i32)*20, self.rect.w, 20);
                    if rr.contains(*x,*y) { self.selected=i; self.open=false; self.state.dirty=true; return true; }
                }
                self.open=false; self.state.dirty=true; false
            }
            _=>false
        }
    }
}
