#![allow(dead_code)]
use crate::screen::{OzoneBuffer, TRect, rgb};
use crate::grfx2;

pub struct TScrollBar {
    pub rect: TRect,
    pub min: i32,
    pub max: i32,
    pub value: i32,
    pub page: i32,
    pub dragging: bool,
}
impl TScrollBar {
    pub fn new(x:i32,y:i32,w:i32,h:i32,min:i32,max:i32,page:i32)->Self{
        Self{rect:TRect::new(x,y,w,h),min,max:value_or(max,min),value:min,page:page.max(1),dragging:false}
    }
    pub fn set_range(&mut self, min:i32,max:i32,page:i32){ self.min=min; self.max=max.max(min); self.page=page.max(1); self.value=self.value.clamp(self.min,self.max); }
    fn track(&self)->TRect{ TRect::new(self.rect.x, self.rect.y+16, self.rect.w, (self.rect.h-32).max(1)) }
    fn thumb_rect(&self)->TRect{
        let track=self.track();
        let range=(self.max-self.min).max(1);
        let thumb_h = ((track.h as i32 * self.page) / (range + self.page)).clamp(16, track.h.max(16));
        let y = track.y + ((self.value-self.min) * (track.h-thumb_h).max(0) / range);
        TRect::new(self.rect.x+1, y, self.rect.w-2, thumb_h)
    }
    pub fn hit_thumb(&self, x:i32,y:i32)->bool{ self.thumb_rect().contains(x,y) }
    pub fn on_mouse_down(&mut self, x:i32,y:i32){
        if self.hit_thumb(x,y) { self.dragging=true; return; }
        if self.rect.contains(x,y) {
            if y < self.thumb_rect().y { self.value = (self.value-self.page).max(self.min); }
            else { self.value = (self.value+self.page).min(self.max); }
        }
    }
    pub fn on_mouse_up(&mut self){ self.dragging=false; }
    pub fn on_mouse_drag(&mut self, _x:i32,y:i32){
        if !self.dragging { return; }
        let track=self.track();
        let range=(self.max-self.min).max(1);
        let thumb_h=self.thumb_rect().h;
        let rel = (y - track.y - thumb_h/2).clamp(0, (track.h-thumb_h).max(0));
        self.value = self.min + rel * range / (track.h-thumb_h).max(1);
    }
    pub unsafe fn draw(&self, buf:&mut OzoneBuffer){
        grfx2::rectfill(buf, self.rect.x, self.rect.y, self.rect.w, self.rect.h, rgb(0xE8,0xE8,0xE8));
        grfx2::rect3d(buf, self.rect.x, self.rect.y, self.rect.w, self.rect.h, rgb(0xFF,0xFF,0xFF), rgb(0x90,0x90,0x90));
        // arrows
        grfx2::rectfill(buf, self.rect.x+1, self.rect.y+1, self.rect.w-2, 14, rgb(0xD8,0xD8,0xD8));
        grfx2::rectfill(buf, self.rect.x+1, self.rect.bottom()-15, self.rect.w-2, 14, rgb(0xD8,0xD8,0xD8));
        let th = self.thumb_rect();
        grfx2::rectfill(buf, th.x, th.y, th.w, th.h, rgb(0xC8,0xCC,0xD2));
        grfx2::rect3d(buf, th.x, th.y, th.w, th.h, rgb(0xFF,0xFF,0xFF), rgb(0x70,0x70,0x70));
    }
}
fn value_or(_a:i32,b:i32)->i32{b}
