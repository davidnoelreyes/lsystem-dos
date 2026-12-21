//! TreeView simple (port de gui/src/xlib/treeview).
use super::{Widget, WidgetState, draw_label};
use super::super::gfx::{Rect, Canvas};
use super::super::events::UiEvent;
use alloc::string::String;
use alloc::vec::Vec;
use win11_shell::Color;

#[derive(Clone)]
pub struct TreeNode { pub label:String, pub depth:u8, pub expanded:bool, pub id:u16 }
pub struct TreeView {
    pub rect: Rect,
    pub state: WidgetState,
    pub nodes: Vec<TreeNode>,
    pub selected: Option<usize>,
    pub scroll: usize,
}
impl TreeView {
    pub fn new(rect:Rect)->Self{ Self{rect,state:WidgetState::new(),nodes:Vec::new(),selected:None,scroll:0} }
    pub fn clear(&mut self){ self.nodes.clear(); self.selected=None; self.scroll=0; }
    pub fn push(&mut self, label:&str, depth:u8, id:u16){ self.nodes.push(TreeNode{label:String::from(label),depth,expanded:true,id}); }
    pub fn hit(&self, pos:(i32,i32))->Option<usize>{
        if !self.rect.contains(pos.0,pos.1) { return None; }
        let row = ((pos.1 - self.rect.y) / 18) as usize;
        let idx = self.scroll + row;
        if idx < self.nodes.len() { Some(idx) } else { None }
    }
}
impl Widget for TreeView {
    fn rect(&self)->Rect{self.rect}
    fn set_rect(&mut self,r:Rect){self.rect=r;}
    fn state(&self)->&WidgetState{&self.state}
    fn state_mut(&mut self)->&mut WidgetState{&mut self.state}
    fn draw(&mut self, cv:&mut Canvas){
        if !self.state.visible { return; }
        cv.fill_rect(self.rect, Color::rgb(0xFF,0xFF,0xFF));
        let max_rows = (self.rect.h / 18).max(1) as usize;
        for i in 0..max_rows {
            let idx = self.scroll + i;
            if idx >= self.nodes.len() { break; }
            let y = self.rect.y + (i as i32)*18;
            if Some(idx)==self.selected { cv.fill_rect(Rect::new(self.rect.x,y,self.rect.w,18), Color::rgb(0xCC,0xE4,0xF7)); }
            let n=&self.nodes[idx];
            let x = self.rect.x + 6 + (n.depth as i32)*14;
            let prefix = if n.expanded { "-" } else { "+" };
            let mut s = String::from(prefix);
            s.push(' ');
            s.push_str(&n.label);
            draw_label(cv, x, y+1, &s, Color::rgb(0x20,0x20,0x20));
        }
        self.state.dirty=false;
    }
    fn handle_event(&mut self, ev:&UiEvent)->bool{
        match ev { UiEvent::MouseDown{x,y,..} => { if let Some(i)=self.hit((*x,*y)){ self.selected=Some(i); self.state.dirty=true; return true; } } _=>{} }
        false
    }
}
