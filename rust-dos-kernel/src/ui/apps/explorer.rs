//! Explorador de archivos (usa ListView/TextBox/ContextMenu).
use alloc::string::String;
use alloc::vec::Vec;
use crate::ui::widgets::listview::{ListView, ListItem};
use crate::ui::widgets::textbox::TextBox;
use crate::ui::widgets::menu::{ContextMenu, MenuItem};
use crate::ui::gfx::Rect;

pub struct ExplorerApp {
    pub path_box: TextBox,
    pub list: ListView,
    pub menu: ContextMenu,
    pub path: String,
}
impl ExplorerApp {
    pub fn new(r:Rect)->Self{
        let path_box = TextBox::new(Rect::new(r.x+10, r.y+10, r.w-20, 28));
        let mut app = Self { path_box, list: ListView::new(Rect::new(r.x+10,r.y+46,r.w-20,r.h-56)), menu: ContextMenu::new(), path: String::from("C:\\") };
        app.path_box.set_text("C:\\");
        app.refresh();
        app
    }
    pub fn refresh(&mut self){
        let mut items = Vec::new();
        if !self.path.eq_ignore_ascii_case("C:\\") {
            items.push(ListItem{text:String::from("[DIR] .."), meta:String::from("<DIR>")});
        }
        let path = self.path.clone();
        crate::dos::for_each_cwd_entry(|e| {
            let mut name=[0u8;64];
            // nombre 8.3 simple
            let mut n=0usize;
            for i in 0..8 { let c=e.name83[i]; if c==b' ' { break; } name[n]=c; n+=1; }
            let mut has_ext=false;
            for i in 8..11 { if e.name83[i]!=b' ' { has_ext=true; break; } }
            if has_ext { name[n]=b'.'; n+=1; for i in 8..11 { let c=e.name83[i]; if c==b' ' { break; } name[n]=c; n+=1; } }
            let nm = core::str::from_utf8(&name[..n]).unwrap_or("?");
            let is_dir = (e.attr & 0x10)!=0;
            let mut text=String::new();
            if is_dir { text.push_str("[DIR] "); } else { text.push_str("      "); }
            text.push_str(nm);
            let meta = if is_dir { String::from("<DIR>") } else { alloc::format!("{} B", e.size) };
            items.push(ListItem{text, meta});
        });
        // mark unused path for now (cwd-based)
        let _ = path;
        self.list.set_items(items);
    }
    pub fn context_menu_items()->Vec<MenuItem> {
        alloc::vec![
            MenuItem{label:String::from("Abrir"), id:1, enabled:true},
            MenuItem{label:String::from("Copiar"), id:2, enabled:true},
            MenuItem{label:String::from("Pegar"), id:3, enabled:true},
            MenuItem{label:String::from("Renombrar"), id:4, enabled:true},
            MenuItem{label:String::from("Eliminar"), id:5, enabled:true},
            MenuItem{label:String::from("Nueva Carpeta"), id:6, enabled:true},
        ]
    }
}
