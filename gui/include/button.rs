// Rust translation of include/button.h (oZone GUI, trunk r248)

pub type l_text = *const u8;
pub type l_ulong = u32;
pub type l_ushort = u16;
pub type l_bool = i32;
pub type p_bitmap = *mut ();
pub type PApplication = *mut ();

pub struct TWidget;
pub struct TButton;
pub type PButton = *mut TButton;
pub type PWidget = *mut TWidget;

pub fn BUTTON(w: *mut TButton) -> *mut TButton { w }

pub const BS_OVER: l_ushort = 0x1;
pub const BS_DOWN: l_ushort = 0x2;

pub struct TButton {
    pub o: TWidget,
    pub Caption: l_text,       ///< Caption
    pub Message: l_ulong,      ///< Message send when clicked
    pub MessageExtra: *mut (),  ///< Extra value sent with message when clicked
    pub Icon: p_bitmap,       ///< Facultative bitmap drawn on button
    pub State: l_ushort,
    pub Flags: l_ushort,
}

pub fn CreateButton(App: PApplication, r: TRect, Caption: l_text, Message: l_ulong) -> PButton { todo!() }
pub fn ButtonSetCaption(b: PButton, Caption: l_text) {}

pub const BF_TEXTUNDERICON: l_ulong = 0x00000001;
pub const BF_DISABLED: l_ulong = 0x00000002;
pub const BF_ALIGNLEFT: l_ulong = 0x00000004;
