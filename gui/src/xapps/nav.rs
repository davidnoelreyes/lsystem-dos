#![allow(dead_code)]
//! Explorador (oZone nav) - estructura real, conectable por callbacks.
extern crate alloc;
use alloc::string::String;
use alloc::vec::Vec;
use crate::xlib::textbox::TTextBox;
use crate::xlib::listview::{TListView, ListItem};
use crate::xlib::scrllbar::TScrollBar;
use crate::xlib::button::TButton;

pub struct ExplorerApp {
    pub path: String,
    pub path_box: TTextBox,
    pub list: TListView,
    pub scroll: TScrollBar,
    pub btn_up: TButton,
    pub btn_refresh: TButton,
}
impl ExplorerApp {
    pub fn new(x:i32,y:i32,w:i32,h:i32)->Self{
        Self{
            path:String::from("C:\\"),
            path_box:TTextBox::new(x+10,y+40,w-20,24),
            list:TListView::new(x+10,y+70,w-40,h-110),
            scroll:TScrollBar::new(x+w-26,y+70,16,h-110,0,0,10),
            btn_up:TButton::new(x+10,y+10,70,24,"Subir"),
            btn_refresh:TButton::new(x+90,y+10,80,24,"Actualizar"),
        }
    }
    pub fn set_entries(&mut self, entries:Vec<ListItem>){ self.list.items = entries; self.list.selected=None; self.list.scroll=0; let max=self.list.items.len() as i32; self.scroll.set_range(0,max, self.list.visible_rows() as i32); }
}
