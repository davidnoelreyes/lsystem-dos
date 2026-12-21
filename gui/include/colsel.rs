// Rust translation of include/colsel.h (oZone GUI, trunk r248)
pub type l_text = *const u8;
pub type l_color = i32;
pub type l_bool = i32;
pub type PList = *mut ();
pub type PListview = *mut ();
pub type PWindow = *mut ();
pub type PLabel = *mut ();
pub type PTextbox = *mut ();
pub struct TWidget;
pub struct TColSelEl;
pub struct TColSelDat;
pub type PColSelEl = *mut TColSelEl;
pub type PColSelDat = *mut TColSelDat;

pub fn COLSELEL(o: *mut TColSelEl) -> *mut TColSelEl { o }

pub struct TColSelEl {
    pub o: TWidget,
    pub a: TColSelDat,
}
pub struct TColSelDat {
    pub hue: PColSelEl, pub sallgh: PColSelEl, pub sr: PColSelEl, pub sg: PColSelEl, pub sb: PColSelEl, pub pal: PColSelEl,
    pub tr: PTextbox, pub tg: PTextbox, pub tb: PTextbox, pub th: PTextbox, pub ts: PTextbox, pub tv: PTextbox, pub thtml: PTextbox, pub tfav: PTextbox,
    pub w: PWindow,
    pub col: PWidget,
    pub l: PLabel,
    pub lv: PListview,
    pub r: i32, pub g: i32, pub b: i32,
    pub h: f32, pub s: f32, pub v: f32,
}

pub fn DialogColor(rgb: RGB, col: &mut l_color) {}
