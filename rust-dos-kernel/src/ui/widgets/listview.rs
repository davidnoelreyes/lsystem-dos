use alloc::string::String;
use alloc::vec::Vec;
use win11_shell::Color;
use super::{Widget, WidgetState, draw_label};
use super::scrollbar::ScrollBar;
use crate::ui::gfx::{Rect, Canvas};
use crate::ui::events::{UiEvent, MouseButton};

#[derive(Clone, Debug)]
pub struct ListItem { pub text:String, pub meta:String }

#[derive(Clone, Debug)]
pub struct ListView {
    pub rect: Rect,
    pub items: Vec<ListItem>,
    pub selected: Option<usize>,
    pub scroll: ScrollBar,
    pub st: WidgetState,
    pub row_h: i32,
    pub activated: Option<usize>,
}
impl ListView {
    pub fn new(r:Rect)->Self{
        let mut sb = ScrollBar::new(Rect::new(r.right()-16,r.y,16,r.h),0,0,1);
        sb.st.visible=true;
        Self{rect:r,items:Vec::new(),selected:None,scroll:sb,st:WidgetState::new(),row_h:20,activated:None}
    }
    pub fn set_items(&mut self, items:Vec<ListItem>){ self.items=items; self.selected=None; self.update_scroll(); }
    pub fn take_activated(&mut self)->Option<usize>{ self.activated.take() }
    fn update_scroll(&mut self){
        let visible = ((self.rect.h-4)/self.row_h).max(1);
        let max = (self.items.len() as i32 - visible).max(0);
        self.scroll.set_range(0,max,visible);
        self.scroll.set_rect(Rect::new(self.rect.right()-16,self.rect.y,16,self.rect.h));
    }
    pub fn ensure_selected_visible(&mut self){
        if let Some(sel)=self.selected {
            let sel=sel as i32;
            if sel < self.scroll.value { self.scroll.value=sel; }
            let visible=((self.rect.h-4)/self.row_h).max(1);
            if sel >= self.scroll.value+visible { self.scroll.value=sel-visible+1; }
        }
    }
}
impl Widget for ListView {
    fn rect(&self)->Rect{ self.rect }
    fn set_rect(&mut self,r:Rect){ self.rect=r; self.update_scroll(); }
    fn state(&self)->&WidgetState{ &self.st }
    fn state_mut(&mut self)->&mut WidgetState{ &mut self.st }
    fn draw(&mut self, cv:&mut Canvas){
        if !self.st.visible { return; }
        cv.fill_rect(self.rect, Color::rgb(0xFB,0xFC,0xFE));
        cv.stroke_rect(self.rect, Color::rgb(0x90,0x98,0xA4));
        let visible = ((self.rect.h-4)/self.row_h).max(1) as usize;
        let start = self.scroll.value.max(0) as usize;
        for i in 0..visible {
            let idx=start+i; if idx>=self.items.len(){ break; }
            let y=self.rect.y+2 + (i as i32)*self.row_h;
            let row=Rect::new(self.rect.x+2,y,(self.rect.w-20).max(1),self.row_h);
            if Some(idx)==self.selected { cv.fill_rect(row, Color::rgb(0xCF,0xE5,0xFF)); }
            draw_label(cv, row.x+4, row.y+2, &self.items[idx].text, Color::rgb(0x10,0x10,0x10));
            let meta_x = self.rect.right()-16- (self.items[idx].meta.len() as i32)*8 - 8;
            if meta_x > row.x+120 { draw_label(cv, meta_x, row.y+2, &self.items[idx].meta, Color::rgb(0x60,0x66,0x70)); }
        }
        self.scroll.draw(cv);
        self.st.dirty=false;
    }
    fn handle_event(&mut self, ev:&UiEvent)->bool{
        if !self.st.visible || !self.st.enabled { return false; }
        if self.scroll.handle_event(ev) { return true; }
        match *ev {
            UiEvent::MouseDown{x,y,button:MouseButton::Left} => {
                if !self.rect.contains(x,y) { self.st.focused=false; return false; }
                self.st.focused=true;
                let row = ((y - (self.rect.y+2))/self.row_h) as i32;
                let idx = self.scroll.value + row;
                if idx>=0 && (idx as usize) < self.items.len() {
                    self.selected = Some(idx as usize);
                    return true;
                }
                false
            }
            UiEvent::MouseDoubleClick{x,y,button:MouseButton::Left} if self.rect.contains(x,y) => {
                let row = ((y - (self.rect.y+2))/self.row_h) as i32;
                let idx = self.scroll.value + row;
                if idx>=0 && (idx as usize) < self.items.len() { self.selected=Some(idx as usize); self.activated=Some(idx as usize); return true; }
                false
            }
            UiEvent::KeyDown{scancode,..} if self.st.focused => {
                match scancode {
                    0x48 => { // up
                        let cur=self.selected.unwrap_or(0) as i32; let n=(cur-1).max(0) as usize; if !self.items.is_empty(){ self.selected=Some(n); self.ensure_selected_visible(); } true
                    }
                    0x50 => { // down
                        let cur=self.selected.unwrap_or(0) as i32; let n=(cur+1).min((self.items.len() as i32 -1).max(0)) as usize; if !self.items.is_empty(){ self.selected=Some(n); self.ensure_selected_visible(); } true
                    }
                    0x1C => { if let Some(s)=self.selected { self.activated=Some(s); true } else { false } }
                    _=>false
                }
            }
            _ => false
        }
    }
}
