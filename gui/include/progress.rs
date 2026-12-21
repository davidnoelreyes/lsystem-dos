// Rust translation of include/progress.h (oZone GUI, trunk r248)
pub type l_ulong = u32;
pub type l_int = i32;
pub type PApplication = *mut ();
pub type TRect = *mut ();
pub type PProgressBar = *mut TProgressBar;

pub struct TWidget;
pub struct TProgressBar {
    pub o: TWidget,
    pub Steps: l_ulong,
    pub Promile: l_ulong,
    pub Step: Option<fn(PProgressBar, l_int) -> l_int>,
}
pub fn PROGRESSBAR(w: *mut TProgressBar) -> *mut TProgressBar { w }
pub fn CreateProgressBar(App: PApplication, r: TRect, Steps: l_ulong) -> PProgressBar { todo!() }
