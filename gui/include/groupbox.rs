// Rust translation of include/groupbox.h (oZone GUI, trunk r248)
pub type l_text = *const u8;
pub type PApplication = *mut ();
pub type TRect = TRect_;
pub type PGroupbox = *mut TGroupbox;

pub struct TWidget;
pub struct TGroupbox {
    pub o: TWidget,
    pub Caption: l_text,
}
pub fn GROUPBOX(w: *mut TGroupbox) -> *mut TGroupbox { w }
pub fn CreateGroupbox(App: PApplication, r: TRect, Caption: l_text) -> PGroupbox { todo!() }
