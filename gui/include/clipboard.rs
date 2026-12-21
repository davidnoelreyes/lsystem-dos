// Rust translation of include/clipboard.h (oZone GUI, trunk r248)

pub type l_ulong = u32;
pub type l_bool = i32;

pub type PClipboardItem = *mut TClipboardItem;

pub struct TClipboardItem {
    pub Type: l_ulong,
    pub Data: *mut (),
    pub GetData: Option<fn(*mut (), l_ulong) -> *mut ()>,
}

pub fn ClipboardFree() {}
pub fn ClipboardGet(Type: l_ulong) -> *mut () { todo!() }
pub fn ClipboardPut(Type: l_ulong, Data: *mut (), Duplicate: l_bool) {}
