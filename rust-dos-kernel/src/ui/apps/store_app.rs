//! App Store DOS (port oZone app panel) - TabBook/ListView/ProgressBar/Button.
use crate::drivers::fb::Framebuffer;
use win11_shell::Color;
use crate::ui::widgets::{label::Label, groupbox::GroupBox, button::Button, progress::ProgressBar, Widget};
use crate::ui::widgets::tabbook::TabBook;
use crate::ui::widgets::listview::{ListView, ListItem};
use crate::ui::widgets::scrollbar::ScrollBar;
use crate::ui::gfx::{Canvas, Rect};

pub struct StoreState { pub selected: usize, pub progress: u8, pub installing: bool }

pub fn draw(fb:&mut Framebuffer, x:i32,y:i32,w:i32,h:i32, st:&StoreState, status:&str) {
    for yy in (y+37)..(y+h) { for xx in (x+1)..(x+w-1) { if (xx as u32)<fb.width() && (yy as u32)<fb.height() { fb.put_pixel(xx as u32, yy as u32, Color::rgb(0xFA,0xFA,0xFA)); } } }
    let clip=Rect::new(x+1,y+37,w-2,h-38);
    let mut cv=Canvas::new(fb,clip);
    let mut tabs = TabBook::new(Rect::new(x+10,y+44,300,28), alloc::vec![alloc::string::String::from("Catalogo"), alloc::string::String::from("Instalados")]);
    tabs.active = 0; tabs.draw(&mut cv);
    let mut gb=GroupBox::new(Rect::new(x+10,y+80,w-24,h-140),"Paquetes");
    gb.draw(&mut cv);
    let mut lv = ListView::new(Rect::new(x+20,y+100,w-220,h-180));
    lv.items.push(ListItem{ text: alloc::string::String::from("links (navegador)"), meta: alloc::string::String::from("ZIP") });
    lv.items.push(ListItem{ text: alloc::string::String::from("edit (editor)"), meta: alloc::string::String::from("ZIP") });
    lv.selected = Some(st.selected);
    lv.draw(&mut cv);
    let mut sb = ScrollBar::new(Rect::new(x+w-60,y+100,16,h-180), 0, 10, 4);
    sb.draw(&mut cv);
    let mut pb=ProgressBar::new(Rect::new(x+20,y+h-60,w-160,18), 100);
    pb.value = st.progress as i32; pb.draw(&mut cv);
    let mut btn=Button::new(Rect::new(x+w-130,y+h-64,100,28), if st.installing {"Instalando..."} else {"Instalar"});
    btn.draw(&mut cv);
    let mut btn2=Button::new(Rect::new(x+w-240,y+h-64,100,28), "Ejecutar");
    btn2.draw(&mut cv);
    let mut ls=Label::new(Rect::new(x+20,y+h-36,w-60,16), status, Color::rgb(0x20,0x60,0x20));
    ls.draw(&mut cv);
}
