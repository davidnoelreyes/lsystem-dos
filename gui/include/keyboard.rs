// Rust translation of include/keyboard.h (oZone GUI, trunk r248)
pub type l_int = i32;
pub type l_ushort = u16;
pub type l_char = i8;
pub type l_bool = i32;
pub type PKeyboardLayout = *mut TKeyboardLayout;
pub type PEvent = *mut ();
pub type TKeybState = *mut ();

pub const KB_ALT_FLAG: l_ushort = 0x01;
pub const KB_CTRL_FLAG: l_ushort = 0x02;
pub const KB_SHIFT_FLAG: l_ushort = 0x04;

pub fn ASCII(e: TKeybState) -> l_int { 0 }
pub fn KEY(e: TKeybState, k: l_int) -> bool { false }
pub fn SCANCODE(e: TKeybState, k: l_int) -> bool { false }
pub fn ALT(e: TKeybState, k: l_int) -> bool { false }
pub fn CTRL(e: TKeybState, k: l_int) -> bool { false }
pub fn SHIFT(e: TKeybState, k: l_int) -> bool { false }
pub fn COMBINE(e: TKeybState, k: l_int, c: l_int) -> bool { false }

pub fn KeyboardEventGenerator(Event: PEvent) {}
pub fn GSSystemKeyboardInstall() {}
pub fn GSSystemKeyboardUnInstall() {}
pub static mut KState: TKeybState = todo!();

pub struct TKeyboardLayout {
    pub accent1: l_int, pub accent2: l_int, pub accent3: l_int, pub accent4: l_int,
    pub accent1_flag: l_int, pub accent2_flag: l_int, pub accent3_flag: l_int, pub accent4_flag: l_int,
    pub ascii_table: [l_ushort; 256],
    pub capslock_table: [l_ushort; 256],
    pub shift_table: [l_ushort; 256],
    pub control_table: [l_ushort; 256],
    pub altgr_lower_table: [l_ushort; 256],
    pub altgr_upper_table: [l_ushort; 256],
    pub accent1_lower_table: [l_ushort; 256],
    pub accent1_upper_table: [l_ushort; 256],
    pub accent2_lower_table: [l_ushort; 256],
    pub accent2_upper_table: [l_ushort; 256],
    pub accent3_lower_table: [l_ushort; 256],
    pub accent3_upper_table: [l_ushort; 256],
    pub accent4_lower_table: [l_ushort; 256],
    pub accent4_upper_table: [l_ushort; 256],
    pub Name: [l_char; 32],
    pub Code: [l_char; 5],
}
pub fn KeyboardSetLayout(l: PKeyboardLayout) {}
pub fn KeyboardGetLayout() -> PKeyboardLayout { todo!() }
pub fn KeyboardInstallLayout() {}
pub fn __KeyboardStop() -> l_bool { false }
pub fn __KeyboardRestart() -> l_bool { false }
