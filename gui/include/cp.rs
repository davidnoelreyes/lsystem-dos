// Rust translation of include/cp.h (oZone GUI, trunk r248)
pub type l_text = *const u8;
pub type l_bool = i32;
pub type PIcon = *mut ();

pub struct TCPPanel {
    pub Name: l_text,
    pub Command: l_text,
    pub Args: l_text,
    pub Icon: PIcon,
    pub Run: Option<fn() -> l_bool>,
}
pub type PCPPanel = *mut TCPPanel;

pub fn CPPANEL(o: *mut TCPPanel) -> *mut TCPPanel { o }
