//! Window Manager (oZone tasks/window inspirado).
use alloc::vec::Vec;
use super::gfx::Rect;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WindowState { Normal, Minimized, Maximized }

#[derive(Clone, Copy, Debug)]
pub struct WindowGeom { pub normal: Rect, pub current: Rect, pub state: WindowState, pub min_w:i32, pub min_h:i32 }
impl WindowGeom {
    pub fn new(r:Rect)->Self{ Self{ normal:r, current:r, state:WindowState::Normal, min_w:220, min_h:120 } }
    pub fn title_bar(&self)->Rect{ Rect::new(self.current.x,self.current.y,self.current.w,36) }
    pub fn close_btn(&self)->Rect{ Rect::new(self.current.x+self.current.w-46,self.current.y+4,36,28) }
    pub fn max_btn(&self)->Rect{ Rect::new(self.current.x+self.current.w-86,self.current.y+4,36,28) }
    pub fn min_btn(&self)->Rect{ Rect::new(self.current.x+self.current.w-126,self.current.y+4,36,28) }
    pub fn content(&self)->Rect{ Rect::new(self.current.x+1,self.current.y+37,(self.current.w-2).max(0),(self.current.h-38).max(0)) }
}

pub struct WindowManager {
    pub z: Vec<usize>, // window indices top-last
    pub drag: Option<(usize,i32,i32,Rect)>,
    pub resize: Option<(usize,i32,i32,Rect,ResizeEdge)>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ResizeEdge { N,S,E,W,NE,NW,SE,SW }

impl WindowManager {
    pub fn new()->Self{ Self{ z:Vec::new(), drag:None, resize:None } }
    pub fn bring_to_front(&mut self, idx:usize){ self.z.retain(|&i| i!=idx); self.z.push(idx); }
    pub fn top(&self)->Option<usize>{ self.z.last().copied() }
    pub fn is_top(&self, idx:usize)->bool{ self.top()==Some(idx) }
    pub fn hit_resize(r:Rect, x:i32, y:i32)->Option<ResizeEdge>{
        let m=6;
        let l=x>=r.x-m && x<=r.x+m;
        let rr=x>=r.right()-m && x<=r.right()+m;
        let t=y>=r.y-m && y<=r.y+m;
        let b=y>=r.bottom()-m && y<=r.bottom()+m;
        match (t,b,l,rr){
            (true,_,true,_)=>Some(ResizeEdge::NW),
            (true,_,_,true)=>Some(ResizeEdge::NE),
            (_,true,true,_)=>Some(ResizeEdge::SW),
            (_,true,_,true)=>Some(ResizeEdge::SE),
            (true,_,_,_)=>Some(ResizeEdge::N),
            (_,true,_,_)=>Some(ResizeEdge::S),
            (_,_,true,_)=>Some(ResizeEdge::W),
            (_,_,_,true)=>Some(ResizeEdge::E),
            _=>None
        }
    }
    pub fn apply_resize(mut r:Rect, edge:ResizeEdge, dx:i32, dy:i32, min_w:i32,min_h:i32)->Rect{
        match edge{
            ResizeEdge::E => { r.w = (r.w+dx).max(min_w); }
            ResizeEdge::S => { r.h = (r.h+dy).max(min_h); }
            ResizeEdge::SE=> { r.w=(r.w+dx).max(min_w); r.h=(r.h+dy).max(min_h); }
            ResizeEdge::W => { let nw=(r.w-dx).max(min_w); r.x += r.w-nw; r.w=nw; }
            ResizeEdge::N => { let nh=(r.h-dy).max(min_h); r.y += r.h-nh; r.h=nh; }
            ResizeEdge::NW=> { let nw=(r.w-dx).max(min_w); let nh=(r.h-dy).max(min_h); r.x+=r.w-nw; r.y+=r.h-nh; r.w=nw; r.h=nh; }
            ResizeEdge::NE=> { r.w=(r.w+dx).max(min_w); let nh=(r.h-dy).max(min_h); r.y+=r.h-nh; r.h=nh; }
            ResizeEdge::SW=> { let nw=(r.w-dx).max(min_w); r.x+=r.w-nw; r.w=nw; r.h=(r.h+dy).max(min_h); }
        }
        r
    }
}
