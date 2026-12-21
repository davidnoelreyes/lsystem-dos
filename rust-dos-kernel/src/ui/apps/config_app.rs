//! Configuración (port oZone) - TabBook/ComboBox/RadioButton/Button/Label/GroupBox.
use crate::drivers::fb::Framebuffer;
use win11_shell::Color;
use crate::ui::widgets::{label::Label, groupbox::GroupBox, button::Button, Widget};
use crate::ui::widgets::tabbook::TabBook;
use crate::ui::widgets::combobox::ComboBox;
use crate::ui::widgets::radiobutton::RadioButton;
use crate::ui::gfx::{Canvas, Rect};

pub struct ConfigState { pub kbd_layout: u8, pub theme_dark: bool } // 0=ES 1=LA 2=US

pub fn draw(fb:&mut Framebuffer, x:i32,y:i32,w:i32,h:i32, st:&ConfigState) {
    for yy in (y+37)..(y+h) { for xx in (x+1)..(x+w-1) { if (xx as u32)<fb.width() && (yy as u32)<fb.height() { fb.put_pixel(xx as u32, yy as u32, Color::rgb(0xF3,0xF3,0xF3)); } } }
    let clip=Rect::new(x+1,y+37,w-2,h-38);
    let mut cv=Canvas::new(fb,clip);
    let mut tabs = TabBook::new(Rect::new(x+10,y+42,260,28), alloc::vec![alloc::string::String::from("Teclado"), alloc::string::String::from("Tema")]);
    tabs.active = 0; tabs.draw(&mut cv);

    let mut gb=GroupBox::new(Rect::new(x+12,y+78,w-28,130),"Teclado");
    gb.draw(&mut cv);
    let layout = match st.kbd_layout { 1=>"Latinoamerica (LA)", 2=>"US English", _=>"Espanol (ES)" };
    let mut l1=Label::new(Rect::new(x+24,y+100,w-60,16), &alloc::format!("Distribucion activa: {}", layout), Color::rgb(0x20,0x20,0x20));
    l1.draw(&mut cv);
    let mut cb = ComboBox::new(Rect::new(x+24,y+124,220,24));
    cb.add("ES Spain"); cb.add("ES LatAm"); cb.add("US Qwerty"); cb.selected = st.kbd_layout as usize; cb.draw(&mut cv);
    let mut r1 = RadioButton::new(Rect::new(x+260,y+104,120,18),"ES",0); r1.selected = st.kbd_layout==0; r1.draw(&mut cv);
    let mut r2 = RadioButton::new(Rect::new(x+260,y+126,120,18),"LA",0); r2.selected = st.kbd_layout==1; r2.draw(&mut cv);
    let mut r3 = RadioButton::new(Rect::new(x+260,y+148,120,18),"US",0); r3.selected = st.kbd_layout==2; r3.draw(&mut cv);

    let mut gb2=GroupBox::new(Rect::new(x+12,y+220,w-28,90),"Tema");
    gb2.draw(&mut cv);
    let theme = if st.theme_dark { "oZone Dark" } else { "oZone Phoenix" };
    let mut l3=Label::new(Rect::new(x+24,y+246,w-60,16), &alloc::format!("Tema activo: {}", theme), Color::rgb(0x20,0x20,0x20));
    l3.draw(&mut cv);
    let mut btn=Button::new(Rect::new(x+24,y+320,120,28),"Aplicar");
    btn.draw(&mut cv);
}
