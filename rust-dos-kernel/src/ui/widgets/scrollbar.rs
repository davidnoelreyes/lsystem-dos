use win11_shell::Color;
use super::{Widget, WidgetState};
use crate::ui::gfx::{Rect, Canvas};
use crate::ui::events::{UiEvent, MouseButton};

#[derive(Clone, Debug)]
pub struct ScrollBar {
    pub rect: Rect,
    pub min: i32,
    pub max: i32,
    pub value: i32,
    pub page: i32,
    pub st: WidgetState,
    pub dragging: bool,
}
impl ScrollBar {
    pub fn new(r:Rect, min:i32,max:i32,page:i32)->Self{ Self{rect:r,min,max:max.max(min),value:min,page:page.max(1),st:WidgetState::new(),dragging:false} }
    pub fn set_range(&mut self,min:i32,max:i32,page:i32){ self.min=min; self.max=max.max(min); self.page=page.max(1); self.value=self.value.clamp(self.min,self.max); }
    fn track(&self)->Rect{ Rect::new(self.rect.x, self.rect.y+16, self.rect.w, (self.rect.h-32).max(1)) }
    fn thumb(&self)->Rect{
        let tr=self.track();
        let range=(self.max-self.min).max(1);
        let th=((tr.h * self.page)/(self.page+range)).clamp(20,tr.h.max(20));
        let travel=(tr.h-th).max(1);
        let y=tr.y + ((self.value-self.min)*travel)/range;
        Rect::new(tr.x+2,y,(tr.w-4).max(4),th)
    }
}
impl Widget for ScrollBar {
    fn rect(&self)->Rect{ self.rect }
    fn set_rect(&mut self,r:Rect){ self.rect=r; }
    fn state(&self)->&WidgetState{ &self.st }
    fn state_mut(&mut self)->&mut WidgetState{ &mut self.st }
    fn draw(&mut self, cv:&mut Canvas){
        if !self.st.visible { return; }
        cv.fill_rect(self.rect, Color::rgb(0xE6,0xEA,0xEE));
        cv.stroke_rect(self.rect, Color::rgb(0xA0,0xA8,0xB2));
        // arrows
        cv.fill_rect(Rect::new(self.rect.x,self.rect.y,self.rect.w,16), Color::rgb(0xD0,0xD6,0xDD));
        cv.fill_rect(Rect::new(self.rect.x,self.rect.bottom()-16,self.rect.w,16), Color::rgb(0xD0,0xD6,0xDD));
        super::draw_label(cv, self.rect.x+4, self.rect.y, "^", Color::rgb(0x20,0x20,0x20));
        super::draw_label(cv, self.rect.x+4, self.rect.bottom()-16, "v", Color::rgb(0x20,0x20,0x20));
        let th=self.thumb();
        cv.fill_rect(th, if self.dragging { Color::rgb(0x70,0x90,0xB0) } else { Color::rgb(0x9A,0xAA,0xBA) });
    }
    fn handle_event(&mut self, ev:&UiEvent)->bool{
        if !self.st.visible || !self.st.enabled { return false; }
        match *ev {
            UiEvent::MouseDown{x,y,button:MouseButton::Left} if self.rect.contains(x,y) => {
                if y < self.rect.y+16 { self.value=(self.value-1).max(self.min); return true; }
                if y >= self.rect.bottom()-16 { self.value=(self.value+1).min(self.max); return true; }
                let th=self.thumb();
                if th.contains(x,y) { self.dragging=true; return true; }
                // click track
                if y < th.y { self.value=(self.value-self.page).max(self.min); } else { self.value=(self.value+self.page).min(self.max); }
                true
            }
            UiEvent::MouseMove{y,..} if self.dragging => {
                let tr=self.track(); let range=(self.max-self.min).max(1);
                let th=((tr.h*self.page)/(self.page+range)).clamp(20,tr.h.max(20));
                let travel=(tr.h-th).max(1);
                let rel=(y-tr.y-th/2).clamp(0,travel);
                self.value = self.min + (rel*range)/travel;
                true
            }
            UiEvent::MouseUp{button:MouseButton::Left,..} => { let d=self.dragging; self.dragging=false; d }
            UiEvent::MouseScroll{y,delta,..} if self.rect.contains(self.rect.x+1,y) || self.dragging => { self.value=(self.value - delta).clamp(self.min,self.max); true }
            _ => false
        }
    }
}
