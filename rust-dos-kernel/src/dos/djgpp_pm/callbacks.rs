//! Callbacks RM (0303h/0304h) - base.
#[derive(Clone,Copy,Debug,Default)]
pub struct RmCallback { pub rm_seg:u16, pub rm_off:u16, pub pm_sel:u16, pub pm_off:u32, pub active:bool }

pub static mut CALLBACKS: [RmCallback; 16] = [RmCallback{rm_seg:0,rm_off:0,pm_sel:0,pm_off:0,active:false};16];

pub fn allocate(pm_sel:u16, pm_off:u32) -> Option<(u16,u16)> {
    unsafe {
        for (i,c) in CALLBACKS.iter_mut().enumerate() {
            if !c.active { *c=RmCallback{rm_seg:0xF000, rm_off:0xB000 + (i as u16)*8, pm_sel, pm_off, active:true}; return Some((c.rm_seg,c.rm_off)); }
        }
    }
    None
}

pub fn free(seg:u16, off:u16) -> bool {
    unsafe { for c in CALLBACKS.iter_mut() { if c.active && c.rm_seg==seg && c.rm_off==off { c.active=false; return true; } } }
    false
}
