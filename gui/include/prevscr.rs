// Rust translation of include/prevscr.h (oZone GUI, trunk r248)
pub type p_bitmap = *mut ();
pub type PApplication = *mut ();
pub type TRect = TRect_;
pub type PPrevScr = *mut TPrevScr;

pub struct TWidget;
pub struct TPrevScr {
    pub o: TWidget,
    pub Scr: p_bitmap,
}
pub fn PREVSCR(o: *mut TPrevScr) -> *mut TPrevScr { o }
pub fn PrevScrSetScr(o: PPrevScr, Scr: p_bitmap) {}
pub fn CreatePrevScr(App: PApplication, r: TRect, Scr: p_bitmap) -> PPrevScr { todo!() }
