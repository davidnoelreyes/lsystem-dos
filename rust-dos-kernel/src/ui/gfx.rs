//! Primitivas gráficas: Rect, clipping, dirty-rects (inspirado en oZone GUI screen/rect).
use alloc::vec::Vec;
use win11_shell::Color;
use crate::drivers::fb::Framebuffer;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct Rect { pub x:i32, pub y:i32, pub w:i32, pub h:i32 }

impl Rect {
    pub const fn new(x:i32,y:i32,w:i32,h:i32)->Self{ Self{x,y,w,h} }
    pub const fn empty()->Self{ Self{x:0,y:0,w:0,h:0} }
    pub fn right(&self)->i32{ self.x+self.w }
    pub fn bottom(&self)->i32{ self.y+self.h }
    pub fn is_empty(&self)->bool{ self.w<=0 || self.h<=0 }
    pub fn contains(&self, px:i32, py:i32)->bool{ px>=self.x && py>=self.y && px<self.right() && py<self.bottom() }
    pub fn intersect(&self, o:&Rect)->Rect{
        let x=self.x.max(o.x); let y=self.y.max(o.y);
        let r=self.right().min(o.right()); let b=self.bottom().min(o.bottom());
        Rect::new(x,y,(r-x).max(0),(b-y).max(0))
    }
    pub fn union(&self, o:&Rect)->Rect{
        if self.is_empty(){ return *o; } if o.is_empty(){ return *self; }
        let x=self.x.min(o.x); let y=self.y.min(o.y);
        let r=self.right().max(o.right()); let b=self.bottom().max(o.bottom());
        Rect::new(x,y,r-x,b-y)
    }
    pub fn inset(&self, d:i32)->Rect{ Rect::new(self.x+d,self.y+d,(self.w-2*d).max(0),(self.h-2*d).max(0)) }
    pub fn intersects(&self,o:&Rect)->bool{ !self.intersect(o).is_empty() }
    // subtract o from self, returning up to 4 remaining rects
    pub fn subtract(&self, o:&Rect, out:&mut Vec<Rect>) {
        let i=self.intersect(o);
        if i.is_empty(){ out.push(*self); return; }
        if i.y > self.y { out.push(Rect::new(self.x,self.y,self.w,i.y-self.y)); }
        if i.bottom() < self.bottom() { out.push(Rect::new(self.x,i.bottom(),self.w,self.bottom()-i.bottom())); }
        if i.x > self.x { out.push(Rect::new(self.x,i.y,i.x-self.x,i.h)); }
        if i.right() < self.right() { out.push(Rect::new(i.right(),i.y,self.right()-i.right(),i.h)); }
    }
}

pub struct ClipStack {
    stack: Vec<Rect>,
}
impl ClipStack {
    pub fn new(screen: Rect)->Self{ let mut v=Vec::new(); v.push(screen); Self{stack:v} }
    pub fn current(&self)->Rect{ *self.stack.last().unwrap_or(&Rect::empty()) }
    pub fn push(&mut self, r:Rect){ let c=self.current().intersect(&r); self.stack.push(c); }
    pub fn pop(&mut self){ if self.stack.len()>1 { self.stack.pop(); } }
}

pub struct Canvas<'a> {
    pub fb: &'a mut Framebuffer,
    pub clip: Rect,
}
impl<'a> Canvas<'a> {
    pub fn new(fb:&'a mut Framebuffer, clip:Rect)->Self{ Self{fb,clip} }
    pub fn put_pixel(&mut self, x:i32,y:i32,c:Color){
        if !self.clip.contains(x,y) { return; }
        if x<0||y<0 { return; }
        let (xu,yu)=(x as u32,y as u32);
        if xu>=self.fb.width()||yu>=self.fb.height(){ return; }
        self.fb.put_pixel(xu,yu,c);
    }
    pub fn blend_pixel(&mut self, x:i32,y:i32,c:Color,a:u8){
        if !self.clip.contains(x,y) { return; }
        if x<0||y<0 { return; }
        let (xu,yu)=(x as u32,y as u32);
        if xu>=self.fb.width()||yu>=self.fb.height(){ return; }
        let bg=self.fb.get_pixel(xu,yu);
        let a=a as u16; let inv=255-a;
        let r=((c.r() as u16*a + bg.r() as u16*inv)/255) as u8;
        let g=((c.g() as u16*a + bg.g() as u16*inv)/255) as u8;
        let b=((c.b() as u16*a + bg.b() as u16*inv)/255) as u8;
        self.fb.put_pixel(xu,yu,Color::rgb(r,g,b));
    }
    pub fn fill_rect(&mut self, r:Rect, c:Color){
        let r=r.intersect(&self.clip);
        for yy in r.y..r.bottom(){ for xx in r.x..r.right(){ let (xu,yu)=(xx as u32,yy as u32); if xu<self.fb.width()&&yu<self.fb.height(){ self.fb.put_pixel(xu,yu,c); } } }
    }
    pub fn fill_rect_alpha(&mut self, r:Rect, c:Color, a:u8){
        let r=r.intersect(&self.clip);
        for yy in r.y..r.bottom(){ for xx in r.x..r.right(){ self.blend_pixel(xx,yy,c,a); } }
    }
    pub fn stroke_rect(&mut self, r:Rect, c:Color){
        self.fill_rect(Rect::new(r.x,r.y,r.w,1),c);
        self.fill_rect(Rect::new(r.x,r.bottom()-1,r.w.max(1),1),c);
        self.fill_rect(Rect::new(r.x,r.y,1,r.h),c);
        self.fill_rect(Rect::new(r.right()-1,r.y,1,r.h),c);
    }
    pub fn fill_round_rect_alpha(&mut self, r:Rect, rad:i32, c:Color, a:u8){
        let rad=rad.max(0).min(r.w/2).min(r.h/2);
        self.fill_rect_alpha(Rect::new(r.x+rad,r.y,r.w-2*rad,r.h), c, a);
        self.fill_rect_alpha(Rect::new(r.x,r.y+rad,rad,r.h-2*rad), c, a);
        self.fill_rect_alpha(Rect::new(r.x+r.w-rad,r.y+rad,rad,r.h-2*rad), c, a);
        for dy in 0..rad { for dx in 0..rad {
            let ddx=rad-dx-1; let ddy=rad-dy-1; if ddx*ddx+ddy*ddy <= rad*rad {
                self.blend_pixel(r.x+dx,r.y+dy,c,a); self.blend_pixel(r.right()-1-dx,r.y+dy,c,a);
                self.blend_pixel(r.x+dx,r.bottom()-1-dy,c,a); self.blend_pixel(r.right()-1-dx,r.bottom()-1-dy,c,a);
            }
        }}
    }
    pub fn hline(&mut self, x:i32,y:i32,w:i32,c:Color){ self.fill_rect(Rect::new(x,y,w,1),c); }
}

pub struct DirtyRects {
    rects: Vec<Rect>,
    max: usize,
}
impl DirtyRects {
    pub fn new()->Self{ Self{rects:Vec::new(), max:64} }
    pub fn clear(&mut self){ self.rects.clear(); }
    pub fn add(&mut self, r:Rect){
        if r.is_empty(){ return; }
        for e in self.rects.iter_mut() { if e.intersects(&r) || e.x==r.x && e.bottom()==r.y { *e = e.union(&r); return; } }
        if self.rects.len() < self.max { self.rects.push(r); }
        else { // merge-all fallback
            let mut u=r; for e in self.rects.iter(){ u=u.union(e); } self.rects.clear(); self.rects.push(u);
        }
    }
    pub fn iter(&self)->core::slice::Iter<'_, Rect>{ self.rects.iter() }
    pub fn is_empty(&self)->bool{ self.rects.is_empty() }
}
