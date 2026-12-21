//! Explorador de archivos (port oZone/FMS) - render con widgets portados.
use crate::drivers::fb::Framebuffer;
use win11_shell::Color;
use crate::ui::widgets::{toolbar::ToolBar, tabs::TabControl, Widget};
use crate::ui::widgets::textbox::TextBox;
use crate::ui::widgets::treeview::TreeView;
use crate::ui::widgets::listview::{ListView, ListItem};
use crate::ui::widgets::scrollbar::ScrollBar;
use crate::ui::gfx::{Canvas, Rect};

pub struct ExplorerState {
    pub count: usize,
    pub sel: usize,
    pub names: [[u8;13]; 32],
    pub isdir: [bool;32],
    pub dual: bool,
    pub tab: usize,
}

pub fn draw(fb: &mut Framebuffer, x:i32,y:i32,w:i32,h:i32, cwd: &str, state:&ExplorerState, text: fn(&mut Framebuffer,i32,i32,&str,Color,Color)) {
    for yy in (y+37)..(y+h) { for xx in (x+1)..(x+w-1) { if xx>=0&&yy>=0 && (xx as u32)<fb.width() && (yy as u32)<fb.height() { fb.put_pixel(xx as u32, yy as u32, Color::rgb(0xF8,0xF8,0xF8)); } } }
    let clip = Rect::new(x+1,y+37,w-2,h-38);
    let mut cv = Canvas::new(fb, clip);
    let mut tb = ToolBar::new(Rect::new(x+1,y+37,w-2,36));
    tb.add("<- Atras", 1); tb.add("Subir",2); tb.add("Nueva Carpeta",3); tb.add("Actualizar",4);
    tb.draw(&mut cv);
    let mut path = TextBox::new(Rect::new(x+10,y+76,w-220,24));
    path.text = alloc::string::String::from(cwd);
    path.draw(&mut cv);
    let mut tree = TreeView::new(Rect::new(x+10,y+104,150,h-150));
    tree.push("C:\\", 0, 1); tree.push("D:\\", 0, 2); tree.draw(&mut cv);
    let mut lv = ListView::new(Rect::new(x+170,y+104,w-210,h-150));
    for idx in 0..state.count.min(32) {
        let mut n=0usize; while n<13 && state.names[idx][n]!=0 { n+=1; }
        let name = core::str::from_utf8(&state.names[idx][..n]).unwrap_or("?");
        lv.items.push(ListItem{ text: alloc::string::String::from(name), meta: if state.isdir[idx]{alloc::string::String::from("<DIR>")} else {alloc::string::String::from("")} });
    }
    lv.selected = Some(state.sel);
    lv.draw(&mut cv);
    let mut sb = ScrollBar::new(Rect::new(x+w-36,y+104,16,h-150), 0, state.count as i32, 10);
    sb.draw(&mut cv);
    drop(cv);
    let _ = text;
}
