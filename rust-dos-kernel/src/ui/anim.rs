//! Animaciones simples (ease-out) para ventanas/menús.
#[derive(Clone, Copy, Debug)]
pub struct Anim {
    pub from:i32, pub to:i32, pub tick:u32, pub dur:u32, pub active:bool,
}
impl Anim {
    pub const fn new(from:i32,to:i32,dur:u32)->Self{ Self{from,to,tick:0,dur,active:true} }
    pub fn value(&self)->i32{
        if !self.active || self.dur==0 { return self.to; }
        let t = if self.tick>=self.dur { self.dur } else { self.tick };
        // ease-out: t*(2-t)
        let num = (t as i32) * (2*self.dur as i32 - t as i32);
        let den = (self.dur as i32) * (self.dur as i32);
        self.from + ((self.to - self.from) * num) / den.max(1)
    }
    pub fn step(&mut self){
        if !self.active { return; }
        if self.tick < self.dur { self.tick += 1; }
        if self.tick >= self.dur { self.active=false; }
    }
    pub fn done(&self)->bool{ !self.active }
}
