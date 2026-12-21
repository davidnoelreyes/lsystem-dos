//! Puente real: el crate `ozone_gui` (../gui, port oZone r248) queda enlazado al kernel.
//! Los módulos de dibujo/eventos del kernel usan esta base para migración incremental.
pub fn linked() -> bool {
    // Referencia simbólica para forzar enlace del crate ozone_gui.
    let _ = core::mem::size_of::<ozone_gui::screen::OzoneBuffer>();
    let _ = core::mem::size_of::<ozone_gui::screen::TRect>();
    true
}

use crate::drivers::fb::Framebuffer;
use win11_shell::Color;
use alloc::alloc::{alloc_zeroed, Layout};

static mut BB: *mut u32 = core::ptr::null_mut();
static mut BB_PIXELS: usize = 0;

pub unsafe fn ensure_backbuffer(width:i32, height:i32) -> *mut u32 {
    let need = (width as usize) * (height as usize);
    if BB.is_null() || BB_PIXELS != need {
        let layout = Layout::from_size_align(need*4, 16).unwrap();
        let ptr = alloc_zeroed(layout) as *mut u32;
        if !ptr.is_null() { BB = ptr; BB_PIXELS = need; }
    }
    BB
}

pub unsafe fn with_backbuffer<R>(fb: &Framebuffer, f: impl FnOnce(&mut ozone_gui::screen::OzoneBuffer) -> R) -> Option<R> {
    let bb = ensure_backbuffer(fb.width() as i32, fb.height() as i32);
    if bb.is_null() { return None; }
    let mut ob = ozone_gui::screen::OzoneBuffer::new(bb, fb.width() as i32, fb.height() as i32, (fb.width() as i32) * 4);
    Some(f(&mut ob))
}

pub unsafe fn present(fb: &mut Framebuffer) {
    if BB.is_null() { return; }
    let w = fb.width() as usize;
    let h = fb.height() as usize;
    let pitch_px = (fb.pitch_bytes() as usize) / 4;
    for y in 0..h {
        let src = BB.add(y*w);
        let dst = (fb.addr() as *mut u32).add(y*pitch_px);
        core::ptr::copy_nonoverlapping(src, dst, w);
    }
}

pub unsafe fn present_rect(fb: &mut Framebuffer, x:i32,y:i32,w:i32,h:i32) {
    if BB.is_null() { return; }
    let fbw = fb.width() as i32;
    let fbh = fb.height() as i32;
    let x0 = x.max(0); let y0 = y.max(0);
    let x1 = (x+w).min(fbw); let y1 = (y+h).min(fbh);
    if x1<=x0 || y1<=y0 { return; }
    let pitch_px = (fb.pitch_bytes() as usize) / 4;
    let width = fbw as usize;
    for yy in y0..y1 {
        let src = BB.add((yy as usize)*width + x0 as usize);
        let dst = (fb.addr() as *mut u32).add((yy as usize)*pitch_px + x0 as usize);
        core::ptr::copy_nonoverlapping(src, dst, (x1-x0) as usize);
    }
}

pub unsafe fn with_buf<R>(fb: &mut Framebuffer, f: impl FnOnce(&mut ozone_gui::screen::OzoneBuffer) -> R) -> R {
    let mut ob = ozone_gui::screen::OzoneBuffer::new(fb.addr() as *mut u32, fb.width() as i32, fb.height() as i32, fb.pitch_bytes() as i32);
    f(&mut ob)
}

pub fn c(c: Color) -> u32 { ((c.r() as u32) << 16) | ((c.g() as u32) << 8) | (c.b() as u32) }
