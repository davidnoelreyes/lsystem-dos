#![allow(dead_code)]
//! Primitivas de screen (port real de oZone GUI screen/grfx) sobre buffer ARGB32.

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TRect { pub x: i32, pub y: i32, pub w: i32, pub h: i32 }

impl TRect {
    pub const fn new(x:i32,y:i32,w:i32,h:i32)->Self { Self{x,y,w,h} }
    pub fn right(&self)->i32 { self.x + self.w }
    pub fn bottom(&self)->i32 { self.y + self.h }
    pub fn is_empty(&self)->bool { self.w<=0 || self.h<=0 }
    pub fn intersect(&self, o:&TRect)->TRect {
        let x=self.x.max(o.x); let y=self.y.max(o.y);
        let r=self.right().min(o.right()); let b=self.bottom().min(o.bottom());
        TRect::new(x,y,(r-x).max(0),(b-y).max(0))
    }
    pub fn contains(&self, px:i32, py:i32)->bool { px>=self.x && py>=self.y && px<self.right() && py<self.bottom() }
}

#[derive(Clone, Copy)]
pub struct OzoneBuffer {
    pub ptr: *mut u32,
    pub width: i32,
    pub height: i32,
    pub pitch_px: i32, // pitch in pixels
    pub clip: TRect,
}

impl OzoneBuffer {
    pub unsafe fn new(ptr:*mut u32, width:i32, height:i32, pitch_bytes:i32) -> Self {
        let pitch_px = if pitch_bytes > 0 { pitch_bytes / 4 } else { width };
        Self { ptr, width, height, pitch_px, clip: TRect::new(0,0,width,height) }
    }
    #[inline(always)]
    pub fn in_bounds(&self, x:i32, y:i32) -> bool {
        x>=0 && y>=0 && x<self.width && y<self.height && self.clip.contains(x,y)
    }
    #[inline(always)]
    pub unsafe fn put_pixel(&mut self, x:i32, y:i32, color:u32) {
        if !self.in_bounds(x,y) { return; }
        let off = (y * self.pitch_px + x) as isize;
        *self.ptr.offset(off) = color;
    }
    #[inline(always)]
    pub unsafe fn get_pixel(&self, x:i32, y:i32) -> u32 {
        if x<0 || y<0 || x>=self.width || y>=self.height { return 0; }
        let off = (y * self.pitch_px + x) as isize;
        *self.ptr.offset(off)
    }
    pub fn set_clip(&mut self, r:TRect) {
        self.clip = r.intersect(&TRect::new(0,0,self.width,self.height));
    }
    pub fn reset_clip(&mut self) {
        self.clip = TRect::new(0,0,self.width,self.height);
    }
}

#[inline(always)]
pub fn rgba(r:u8,g:u8,b:u8,a:u8)->u32 { ((a as u32)<<24)|((r as u32)<<16)|((g as u32)<<8)|(b as u32) }
#[inline(always)]
pub fn rgb(r:u8,g:u8,b:u8)->u32 { rgba(r,g,b,0xFF) }
#[inline(always)]
pub fn r(c:u32)->u8 { ((c>>16)&0xFF) as u8 }
#[inline(always)]
pub fn g(c:u32)->u8 { ((c>>8)&0xFF) as u8 }
#[inline(always)]
pub fn b(c:u32)->u8 { (c&0xFF) as u8 }
#[inline(always)]
pub fn a(c:u32)->u8 { ((c>>24)&0xFF) as u8 }
