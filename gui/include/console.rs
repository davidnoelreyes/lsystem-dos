// Rust translation of include/console.h (oZone GUI, trunk r248)
pub type l_text = *const u8;
pub type l_ulong = u32;
pub type l_long = i32;
pub type l_uchar = u8;
pub type PApplication = *mut ();
pub type PWindow = *mut ();
pub type PConWdg = *mut TConWdg;
pub type PConsole = *mut TConsole;
pub type PTimer = *mut ();

pub struct TWidget;
pub struct TConWdg {
    pub w: TWidget,
    pub o: PConsole,
}
pub struct TConsole {
    pub Color: l_uchar,
    pub flags: l_long,
    pub cursor: l_long,
    pub w: PWindow,
    pub box_: PConWdg,
    pub t: PTimer,
    pub t1: PTimer,
    pub VideoMem: [char; 24 * 80],
    pub VideoMem1: [char; 24 * 80],
    pub cur: l_text,
    pub cur1: l_text,
    pub KeyBuffer: [i32; 256],
    pub KeyNb: l_long,
    pub App: PApplication,
}

pub fn GetKey(App: PApplication) -> l_int { 0 }
pub fn Printf(App: PApplication, Format: l_text, ...) {}
pub fn Prompt(App: PApplication) -> l_text { todo!() }
