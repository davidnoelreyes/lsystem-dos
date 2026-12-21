// Rust translation of include/label.h (oZone GUI, trunk r248)
pub type l_text = *const u8;
pub type l_color = i32;
pub type PApplication = *mut ();
pub type TRect = *mut ();
pub type BITMAP = *mut ();
pub type PIcon = *mut ();

pub struct TWidget;
pub type PLabel = *mut TLabel;
pub type PImageLabel = *mut TImageLabel;

pub fn LABEL(w: *mut TLabel) -> *mut TLabel { w }
pub fn IMAGELABEL(w: *mut TImageLabel) -> *mut TImageLabel { w }

pub struct TLabel {
    pub o: TWidget,
    pub Caption: l_text,
    pub FontColor: l_color,
}
pub struct TImageLabel {
    pub o: TWidget,
    pub Ico: BITMAP,
    pub Flags: l_ulong,
}

pub fn CreateLabel(App: PApplication, r: TRect, Caption: l_text) -> PLabel { todo!() }
pub fn LabelSetText(l: PLabel, Format: l_text, ...) {}
pub fn LabelSetTextEx(l: PLabel, Caption: l_text) {}
pub fn CreateImageLabel(App: PApplication, r: TRect, Ico: BITMAP) -> PImageLabel { todo!() }
