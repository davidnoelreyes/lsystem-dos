// Rust translation of include/checkbox.h (oZone GUI, trunk r248)

pub type l_text = *const u8;
pub type l_bool = i32;
pub type PApplication = *mut ();
pub type TRect = *mut ();

pub struct TWidget;
pub struct TCheckbox;
pub type PCheckbox = *mut TCheckbox;
pub type PWidget = *mut TWidget;

pub fn CHECKBOX(o: *mut TCheckbox) -> *mut TCheckbox { o }

pub struct TCheckbox {
    pub o: TWidget,
    pub Checked: l_bool,
    pub Caption: l_text, // char*
}

pub fn CreateCheckbox(App: PApplication, r: TRect, Caption: l_text) -> PCheckbox { todo!() }
