//! App Store DOS (catálogo + progreso).
use alloc::string::String;
use alloc::vec::Vec;
use crate::ui::widgets::listview::{ListView, ListItem};
use crate::ui::widgets::textbox::TextBox;
use crate::ui::widgets::progress::ProgressBar;
use crate::ui::widgets::tabs::TabControl;
use crate::ui::gfx::Rect;

pub struct StoreApp {
    pub tabs: TabControl,
    pub search: TextBox,
    pub list: ListView,
    pub progress: ProgressBar,
}
impl StoreApp {
    pub fn new(r:Rect)->Self{
        let mut tabs = TabControl::new(Rect::new(r.x+10,r.y+10,r.w-20,r.h-20), alloc::vec![String::from("Juegos"),String::from("Utilidades"),String::from("Red")]);
        let search = TextBox::new(Rect::new(r.x+20,r.y+50,r.w-40,28));
        let mut list = ListView::new(Rect::new(r.x+20,r.y+86,r.w-40,r.h-140));
        list.set_items(alloc::vec![
            ListItem{text:String::from("LINKS.EXE - navegador web"), meta:String::from("red")},
            ListItem{text:String::from("READNTFS.EXE - lector NTFS"), meta:String::from("util")},
            ListItem{text:String::from("DOOM (demo)"), meta:String::from("juego")},
        ]);
        let progress = ProgressBar::new(Rect::new(r.x+20,r.bottom()-44,r.w-40,20), 100);
        let _=tabs.content_rect();
        Self{tabs,search,list,progress}
    }
}
