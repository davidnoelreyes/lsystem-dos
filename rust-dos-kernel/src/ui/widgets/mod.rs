//! Widgets base (inspirado en oZone GUI widget/button/textbox/listview/menu/scrollbar).
pub mod button;
pub mod textbox;
pub mod listview;
pub mod scrollbar;
pub mod menu;
pub mod progress;
pub mod checkbox;
pub mod tabs;
pub mod label;
pub mod groupbox;
pub mod slider;
pub mod toolbar;
pub mod treeview;
pub mod window;
pub mod tabbook;
pub mod radiobutton;
pub mod combobox;

use alloc::string::String;
use alloc::vec::Vec;
use super::gfx::{Rect, Canvas};
use super::events::UiEvent;

#[derive(Clone, Copy, Debug, Default)]
pub struct WidgetState {
    pub visible: bool,
    pub enabled: bool,
    pub focused: bool,
    pub hovered: bool,
    pub dirty: bool,
}
impl WidgetState { pub fn new()->Self{ Self{visible:true,enabled:true,focused:false,hovered:false,dirty:true} } }

pub trait Widget {
    fn rect(&self) -> Rect;
    fn set_rect(&mut self, r:Rect);
    fn state(&self) -> &WidgetState;
    fn state_mut(&mut self) -> &mut WidgetState;
    fn draw(&mut self, cv:&mut Canvas);
    fn handle_event(&mut self, ev:&UiEvent) -> bool { let _=ev; false }
}

pub fn draw_label(cv:&mut Canvas, x:i32, y:i32, s:&str, fg:win11_shell::Color) {
    // simple 8x16 font draw via framebuffer through canvas clip
    use crate::font::{self, GLYPH_HEIGHT, GLYPH_WIDTH};
    let mut cx=x; let mut cy=y;
    for b in s.bytes() {
        if b==b'\n' { cx=x; cy+=GLYPH_HEIGHT as i32; continue; }
        for row in 0..GLYPH_HEIGHT {
            let bits = font::glyph_row(b, row as u32);
            for col in 0..GLYPH_WIDTH { if (bits >> (7-col)) & 1 == 1 { cv.put_pixel(cx+col as i32, cy+row as i32, fg); } }
        }
        cx += GLYPH_WIDTH as i32;
    }
}
