// Rust translation of include/canvas.h (oZone GUI, trunk r248)

pub type l_text = *const u8;
pub type PApplication = *mut ();
pub type TRect = TRect_;

pub struct TWidget;
pub struct TCanvas;
pub type PCanvas = *mut TCanvas;
pub type PWidget = *mut TWidget;
pub type TRect = *mut ();

pub fn CreateCanvas(App: PApplication, r: TRect) -> PCanvas { todo!() }
