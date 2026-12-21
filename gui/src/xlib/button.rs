#![allow(dead_code)]
use crate::screen::{OzoneBuffer, TRect, rgb};
use crate::grfx2;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ButtonState { Normal, Hover, Pressed, Disabled }

pub struct TButton {
    pub rect: TRect,
    pub label: &'static str,
    pub state: ButtonState,
}
impl TButton {
    pub fn new(x:i32,y:i32,w:i32,h:i32,label:&'static str)->Self{
        Self{rect:TRect::new(x,y,w,h),label,state:ButtonState::Normal}
    }
    pub fn hit_test(&self, x:i32,y:i32)->bool{ self.rect.contains(x,y) }
    pub unsafe fn draw(&self, buf:&mut OzoneBuffer) {
        let (bg, l, d) = match self.state {
            ButtonState::Pressed => (rgb(0xC0,0xC4,0xC8), rgb(0x80,0x80,0x80), rgb(0xFF,0xFF,0xFF)),
            ButtonState::Disabled => (rgb(0xD0,0xD0,0xD0), rgb(0xE0,0xE0,0xE0), rgb(0xA0,0xA0,0xA0)),
            _ => (rgb(0xE0,0xE4,0xE8), rgb(0xFF,0xFF,0xFF), rgb(0x70,0x70,0x70)),
        };
        grfx2::rectfill(buf, self.rect.x, self.rect.y, self.rect.w, self.rect.h, bg);
        grfx2::rect3d(buf, self.rect.x, self.rect.y, self.rect.w, self.rect.h, l, d);
        let _ = self.label; // texto se dibuja por el renderer de texto del kernel/gui
    }
}
