//! Terminal DOS GUI (port oZone console) - usa widgets TextBox/Label/GroupBox y FreeCOM.
use crate::drivers::fb::Framebuffer;
use win11_shell::Color;
use crate::ui::widgets::{label::Label, Widget};
use crate::ui::widgets::textbox::TextBox;
use crate::ui::widgets::listview::{ListView, ListItem};
use crate::ui::widgets::scrollbar::ScrollBar;
use crate::ui::gfx::{Canvas, Rect};

pub fn draw_frame(fb:&mut Framebuffer, x:i32,y:i32,w:i32,h:i32) {
    for yy in (y+37)..(y+h) { for xx in (x+1)..(x+w-1) { if (xx as u32)<fb.width() && (yy as u32)<fb.height() { fb.put_pixel(xx as u32, yy as u32, Color::rgb(0x1E,0x1E,0x1E)); } } }
    let clip=Rect::new(x+1,y+37,w-2,h-38);
    let mut cv=Canvas::new(fb,clip);
    let mut l=Label::new(Rect::new(x+10,y+42,w-20,16), "L-SYSTEM DOS - shell real conectado a FAT/INT21h", Color::rgb(0x9A,0xD8,0x6E));
    l.draw(&mut cv);
    let mut out = ListView::new(Rect::new(x+8,y+60,w-36,h-90));
    out.items.push(ListItem{ text: alloc::string::String::from("Salida de terminal (buffer) -> freecom::shell::run_line()"), meta: alloc::string::String::new() });
    out.draw(&mut cv);
    let mut sb = ScrollBar::new(Rect::new(x+w-24,y+60,16,h-90), 0, 100, 10);
    sb.draw(&mut cv);
    let mut input = TextBox::new(Rect::new(x+8,y+h-34,w-20,24));
    input.text = alloc::string::String::from("C:\\> ");
    input.draw(&mut cv);
}
