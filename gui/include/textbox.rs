// Rust translation of include/textbox.h (oZone GUI, trunk r248)
pub type l_text = *const u8;
pub type l_ulong = u32;
pub type l_int = i32;
pub type PApplication = *mut ();
pub type TRect = *mut ();
pub type FONT = *mut ();
pub type PTextbox = *mut TTextbox;

pub struct TWidget;
pub struct TScrollWidget;
pub type TScrollWidgetPtr = *mut TScrollWidget;
pub type PTimer = *mut ();

pub struct TTextbox {
    pub o: TScrollWidget,
    pub Font: FONT,
    pub Flags: l_ulong,
    pub Text: l_text,
    pub SelPos: l_text,
    pub SelPosEnd: l_text,
    pub DragPos: l_text,
    pub ValidMsg: l_ulong,
    pub Tmr: PTimer,
}

pub const TBF_EDITABLE: l_ulong = 0x0001;
pub const TBF_MULTILINE: l_ulong = 0x0002;
pub const TBF_TIMERHIDECURSOR: l_ulong = 0x0004;
pub const TBF_PASSWORD: l_ulong = 0x0008;
pub const TBF_DRAGING: l_ulong = 0x0010;
pub const TBF_PREDRAG: l_ulong = 0x0020;

pub fn TEXTBOX(w: *mut TTextbox) -> *mut TTextbox { w }
pub fn CreateTextbox(App: PApplication, r: TRect, Flags: l_ulong) -> PTextbox { todo!() }
pub fn TextBoxSetTextEx(o: PTextbox, Txt: l_text) {}
pub fn TextBoxSetText(o: PTextbox, Format: l_text, ...) {}
