#![allow(dead_code)]
//! Terminal/Console (oZone console) - estructura real, conectable a FreeCOM por callback.
extern crate alloc;
use alloc::string::String;
use alloc::vec::Vec;
use crate::xlib::textbox::TTextBox;
use crate::xlib::listview::{TListView, ListItem};
use crate::xlib::scrllbar::TScrollBar;

pub struct TerminalApp {
    pub input: TTextBox,
    pub output: TListView,
    pub scroll: TScrollBar,
    pub history: Vec<String>,
    pub history_pos: usize,
}
impl TerminalApp {
    pub fn new(x:i32,y:i32,w:i32,h:i32)->Self{
        Self{
            input:TTextBox::new(x+10,y+h-34,w-20,24),
            output:TListView::new(x+10,y+40,w-40,h-84),
            scroll:TScrollBar::new(x+w-26,y+40,16,h-84,0,0,10),
            history:Vec::new(),
            history_pos:0,
        }
    }
    pub fn push_line(&mut self, line:&str){ self.output.items.push(ListItem{text:String::from(line), is_dir:false, size:0}); let max=self.output.items.len() as i32; self.scroll.set_range(0,max,self.output.visible_rows() as i32); self.output.scroll = self.output.items.len().saturating_sub(self.output.visible_rows()); }
    pub fn submit(&mut self)->String{ let line=self.input.text.clone(); if !line.is_empty(){ self.history.push(line.clone()); self.history_pos=self.history.len(); } self.input.text.clear(); self.input.cursor=0; line }
}
