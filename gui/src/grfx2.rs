#![allow(dead_code)]
//! Primitivas gráficas reales (port de grfx2.c/screen.c oZone GUI r248) sobre OzoneBuffer.

use crate::screen::{OzoneBuffer, TRect, rgb, r,g,b,a};

#[inline(always)]
fn clamp_u8(v:i32)->u8 { if v<0 {0} else if v>255 {255} else {v as u8} }

#[inline(always)]
pub unsafe fn put_pixel(buf:&mut OzoneBuffer, x:i32, y:i32, color:u32) {
    buf.put_pixel(x,y,color);
}

pub unsafe fn hline(buf:&mut OzoneBuffer, x1:i32, x2:i32, y:i32, color:u32) {
    if y < buf.clip.y || y >= buf.clip.bottom() || y < 0 || y >= buf.height { return; }
    let mut sx = x1.min(x2);
    let mut ex = x1.max(x2);
    sx = sx.max(buf.clip.x).max(0);
    ex = ex.min(buf.clip.right()-1).min(buf.width-1);
    let mut x=sx;
    while x<=ex { buf.put_pixel(x,y,color); x+=1; }
}

pub unsafe fn vline(buf:&mut OzoneBuffer, x:i32, y1:i32, y2:i32, color:u32) {
    if x < buf.clip.x || x >= buf.clip.right() || x < 0 || x >= buf.width { return; }
    let mut sy = y1.min(y2);
    let mut ey = y1.max(y2);
    sy = sy.max(buf.clip.y).max(0);
    ey = ey.min(buf.clip.bottom()-1).min(buf.height-1);
    let mut y=sy;
    while y<=ey { buf.put_pixel(x,y,color); y+=1; }
}

pub unsafe fn rectfill(buf:&mut OzoneBuffer, x:i32,y:i32,w:i32,h:i32,color:u32) {
    let rct = TRect::new(x,y,w,h).intersect(&buf.clip).intersect(&TRect::new(0,0,buf.width,buf.height));
    if rct.is_empty() { return; }
    let mut yy=rct.y;
    while yy < rct.bottom() {
        let mut xx=rct.x;
        while xx < rct.right() {
            let off = (yy * buf.pitch_px + xx) as isize;
            *buf.ptr.offset(off) = color;
            xx+=1;
        }
        yy+=1;
    }
}

pub unsafe fn rect(buf:&mut OzoneBuffer, x:i32,y:i32,w:i32,h:i32,color:u32) {
    if w<=0 || h<=0 { return; }
    hline(buf,x,x+w-1,y,color);
    hline(buf,x,x+w-1,y+h-1,color);
    vline(buf,x,y,y+h-1,color);
    vline(buf,x+w-1,y,y+h-1,color);
}

pub unsafe fn rect3d(buf:&mut OzoneBuffer, x:i32,y:i32,w:i32,h:i32, light:u32, dark:u32) {
    if w<=0 || h<=0 { return; }
    // borde biselado tipo oZone: claro arriba/izq, oscuro abajo/der
    hline(buf,x,x+w-1,y,light);
    vline(buf,x,y,y+h-1,light);
    hline(buf,x,x+w-1,y+h-1,dark);
    vline(buf,x+w-1,y,y+h-1,dark);
}

pub unsafe fn rect3d_raised(buf:&mut OzoneBuffer, x:i32,y:i32,w:i32,h:i32) {
    let light = rgb(0xFF,0xFF,0xFF);
    let mid = rgb(0xDF,0xDF,0xDF);
    let dark = rgb(0x7A,0x7A,0x7A);
    let darker = rgb(0x40,0x40,0x40);
    hline(buf,x,x+w-1,y,light);
    vline(buf,x,y,y+h-1,light);
    hline(buf,x+1,x+w-2,y+1,mid);
    vline(buf,x+1,y+1,y+h-2,mid);
    hline(buf,x,x+w-1,y+h-1,darker);
    vline(buf,x+w-1,y,y+h-1,darker);
    hline(buf,x+1,x+w-2,y+h-2,dark);
    vline(buf,x+w-2,y+1,y+h-2,dark);
}

pub unsafe fn gradient_h(buf:&mut OzoneBuffer, x:i32,y:i32,w:i32,h:i32, c1:u32, c2:u32) {
    let rct = TRect::new(x,y,w,h).intersect(&buf.clip).intersect(&TRect::new(0,0,buf.width,buf.height));
    if rct.is_empty() { return; }
    let den = if w>1 { (w-1) as i32 } else { 1 };
    let mut yy=rct.y;
    while yy < rct.bottom() {
        let mut xx=rct.x;
        while xx < rct.right() {
            let t = ((xx - x) * 255 / den).clamp(0,255);
            let it = 255 - t;
            let rr = ((r(c1) as i32 * it + r(c2) as i32 * t) / 255) as u8;
            let gg = ((g(c1) as i32 * it + g(c2) as i32 * t) / 255) as u8;
            let bb = ((b(c1) as i32 * it + b(c2) as i32 * t) / 255) as u8;
            let off = (yy * buf.pitch_px + xx) as isize;
            *buf.ptr.offset(off) = rgb(rr,gg,bb);
            xx+=1;
        }
        yy+=1;
    }
}

pub unsafe fn gradient_v(buf:&mut OzoneBuffer, x:i32,y:i32,w:i32,h:i32, c1:u32, c2:u32) {
    let rct = TRect::new(x,y,w,h).intersect(&buf.clip).intersect(&TRect::new(0,0,buf.width,buf.height));
    if rct.is_empty() { return; }
    let den = if h>1 { (h-1) as i32 } else { 1 };
    let mut yy=rct.y;
    while yy < rct.bottom() {
        let t = ((yy - y) * 255 / den).clamp(0,255);
        let it = 255 - t;
        let rr = ((r(c1) as i32 * it + r(c2) as i32 * t) / 255) as u8;
        let gg = ((g(c1) as i32 * it + g(c2) as i32 * t) / 255) as u8;
        let bb = ((b(c1) as i32 * it + b(c2) as i32 * t) / 255) as u8;
        let color = rgb(rr,gg,bb);
        let mut xx=rct.x;
        while xx < rct.right() {
            let off = (yy * buf.pitch_px + xx) as isize;
            *buf.ptr.offset(off) = color;
            xx+=1;
        }
        yy+=1;
    }
}

#[inline(always)]
pub fn blend_pixel(src:u32, dst:u32, alpha:u8) -> u32 {
    let aa = alpha as i32;
    let ia = 255 - aa;
    let rr = clamp_u8((r(src) as i32 * aa + r(dst) as i32 * ia) / 255);
    let gg = clamp_u8((g(src) as i32 * aa + g(dst) as i32 * ia) / 255);
    let bb = clamp_u8((b(src) as i32 * aa + b(dst) as i32 * ia) / 255);
    rgb(rr,gg,bb)
}

pub unsafe fn alpha_blend_pixel(buf:&mut OzoneBuffer, x:i32, y:i32, color:u32, alpha:u8) {
    if !buf.in_bounds(x,y) { return; }
    let off = (y * buf.pitch_px + x) as isize;
    let dst = *buf.ptr.offset(off);
    *buf.ptr.offset(off) = blend_pixel(color, dst, alpha);
}

pub unsafe fn rectfill_alpha(buf:&mut OzoneBuffer, x:i32,y:i32,w:i32,h:i32,color:u32,alpha:u8) {
    let rct = TRect::new(x,y,w,h).intersect(&buf.clip).intersect(&TRect::new(0,0,buf.width,buf.height));
    if rct.is_empty() { return; }
    let mut yy=rct.y;
    while yy < rct.bottom() {
        let mut xx=rct.x;
        while xx < rct.right() {
            let off = (yy * buf.pitch_px + xx) as isize;
            let dst = *buf.ptr.offset(off);
            *buf.ptr.offset(off) = blend_pixel(color, dst, alpha);
            xx+=1;
        }
        yy+=1;
    }
}

pub unsafe fn blit_argb(buf:&mut OzoneBuffer, x:i32, y:i32, w:i32, h:i32, src:*const u32, src_pitch_px:i32) {
    if src.is_null() || w<=0 || h<=0 { return; }
    let mut sy=0;
    while sy < h {
        let dy = y + sy;
        if dy >= buf.clip.y && dy < buf.clip.bottom() && dy >= 0 && dy < buf.height {
            let mut sx=0;
            while sx < w {
                let dx = x + sx;
                if dx >= buf.clip.x && dx < buf.clip.right() && dx >= 0 && dx < buf.width {
                    let c = *src.offset((sy*src_pitch_px + sx) as isize);
                    let alpha = a(c);
                    if alpha == 0 { sx+=1; continue; }
                    if alpha == 255 { *buf.ptr.offset((dy*buf.pitch_px + dx) as isize) = c; }
                    else { alpha_blend_pixel(buf, dx, dy, c, alpha); }
                }
                sx+=1;
            }
        }
        sy+=1;
    }
}
