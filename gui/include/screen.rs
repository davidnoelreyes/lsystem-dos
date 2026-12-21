// Rust translation of include/screen.h (oZone GUI, trunk r248)
pub type l_int = i32;
pub type l_bool = i32;
pub type p_bitmap = *mut ();
pub type TRect = TRect_;

pub static mut GSScreenWidth: l_int = 0;
pub static mut GSScreenHeight: l_int = 0;
pub static mut GSScreenDepth: l_int = 0;
pub static mut GSScreenRefreshRate: l_int = 0;
pub static mut StartLogo: p_bitmap = todo!();
pub static mut StartRect: TRect = todo!();

pub fn GSSystemScreenInit() -> l_int { 0 }
pub fn __ScreenRestartGraphics() -> l_bool { false }
pub fn __ScreenTextMode() -> l_bool { false }
