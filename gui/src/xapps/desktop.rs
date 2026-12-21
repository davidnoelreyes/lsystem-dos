#![allow(dead_code)]
//! Desktop oZone GUI (port de desktop.c/tasks.c) - implementacion real.
use crate::screen::{OzoneBuffer, TRect, rgb};
use crate::grfx2;

pub struct DesktopTheme {
    pub bg_top: u32,
    pub bg_bottom: u32,
    pub taskbar: u32,
}
impl DesktopTheme {
    pub fn ozone_phoenix() -> Self {
        Self { bg_top: rgb(0x10,0x4A,0x7A), bg_bottom: rgb(0x2A,0x7A,0xA8), taskbar: rgb(0xD8,0xDC,0xE2) }
    }
}

pub unsafe fn draw_wallpaper(buf:&mut OzoneBuffer, theme:&DesktopTheme) {
    grfx2::gradient_v(buf, 0,0, buf.width, buf.height, theme.bg_top, theme.bg_bottom);
    let cx = buf.width * 2 / 3;
    let cy = buf.height / 2 - 30;
    let mut y= (cy-120).max(0);
    while y < (cy+120).min(buf.height) {
        let mut x=(cx-180).max(0);
        while x < (cx+180).min(buf.width) {
            let dx = x-cx; let dy=y-cy;
            let d2 = dx*dx/3 + dy*dy;
            if d2 < 12000 {
                let a = ((12000 - d2) * 40 / 12000) as u8;
                grfx2::alpha_blend_pixel(buf,x,y,rgb(0xB0,0xE8,0xFF),a);
            }
            x+=2;
        }
        y+=2;
    }
}

pub unsafe fn draw_taskbar(buf:&mut OzoneBuffer, theme:&DesktopTheme, width:i32, height:i32, start_open:bool, active_labels:&[&str]) {
    let y = height - 40;
    grfx2::rectfill(buf, 0,y,width,40, theme.taskbar);
    grfx2::rect3d(buf, 0,y,width,2, rgb(0xFF,0xFF,0xFF), rgb(0x80,0x80,0x80));
    // boton inicio L-SYSTEM
    let btn = TRect::new(6, y+6, 86, 28);
    let (l,d) = if start_open { (rgb(0x80,0x80,0x80), rgb(0xFF,0xFF,0xFF)) } else { (rgb(0xFF,0xFF,0xFF), rgb(0x80,0x80,0x80)) };
    grfx2::rectfill(buf, btn.x,btn.y,btn.w,btn.h, rgb(0xC8,0xD8,0xC8));
    grfx2::rect3d(buf, btn.x,btn.y,btn.w,btn.h, l,d);
    // pestañas de ventanas
    let mut tx = 104i32;
    let mut i = 0usize;
    while i < active_labels.len() && tx < width-180 {
        let tw = 110i32;
        grfx2::rectfill(buf, tx, y+8, tw, 24, rgb(0xE8,0xEC,0xF0));
        grfx2::rect3d(buf, tx, y+8, tw, 24, rgb(0xFF,0xFF,0xFF), rgb(0x80,0x80,0x80));
        let _ = active_labels[i];
        tx += tw + 6;
        i += 1;
    }
    // bandeja derecha
    grfx2::rect3d(buf, width-170, y+8, 160, 24, rgb(0x90,0x90,0x90), rgb(0xFF,0xFF,0xFF));
}

pub unsafe fn draw_icon(buf:&mut OzoneBuffer, x:i32, y:i32, selected:bool) {
    if selected { grfx2::rectfill_alpha(buf, x-4,y-4, 56, 56, rgb(0x60,0xA0,0xD8), 80); }
    grfx2::rectfill(buf, x+8,y+8, 32, 24, rgb(0xF2,0xD0,0x70));
    grfx2::rect3d(buf, x+8,y+8, 32, 24, rgb(0xFF,0xF0,0xA0), rgb(0xA0,0x70,0x20));
    grfx2::rectfill(buf, x+8,y+4, 14, 6, rgb(0xF2,0xD0,0x70));
}
