// Rust translation of include/slider.h (oZone GUI, trunk r248)
pub type l_text = *const u8;
pub type l_ulong = u32;
pub type l_uchar = u8;
pub type l_char = i8;
pub type PApplication = *mut ();
pub type TRect = *mut ();
pub type PSlider = *mut TSlider;

pub struct TWidget;
pub struct TSlider {
    pub o: TWidget,
    pub Value: l_ulong,
    pub Steps: l_ulong,
    pub State: l_char,
    pub PointValue: l_ulong,
    pub Notify: Option<fn(PSlider, l_uchar, l_ulong)>,
}

pub const SL_SCROLLUP: l_ulong = 0x00FF1100;
pub const SL_SCROLLDOWN: l_ulong = 0x00FF1200;
pub const SCTX_START: l_uchar = 0x01;
pub const SCTX_SLIDING: l_uchar = 0x02;
pub const SCTX_SET: l_uchar = 0x03;

pub fn SLIDER(w: *mut TSlider) -> *mut TSlider { w }
pub fn CreateSlider(App: PApplication, r: TRect, Steps: l_ulong) -> PSlider { todo!() }
