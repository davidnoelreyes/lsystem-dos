// Rust translation of src/list.c (oZone GUI, trunk r248)
pub type l_long = i32;
pub type l_int = i32;
pub type l_ulong = u32;
pub type l_text = *const u8;
pub type l_bool = i32;
pub type l_ptr = *mut ();
pub type PList = *mut ();
pub type PListItem = *mut TListItem;

pub struct TListItem {
    pub Key: l_text,
    pub Data: l_ptr,
    pub FreeData: Option<fn(l_ptr)>,
}
pub fn NewListItem(Key: l_text, Data: l_ptr, FreeData: Option<fn(l_ptr)>) -> PListItem { todo!() }
pub fn NewListItemEx(Key: l_text, Data: l_ptr, FreeData: Option<fn(l_ptr)>, DataType: l_ulong, DataSize: l_ulong) -> PListItem { todo!() }
pub fn ListAddItemBefore(o: PList, i: PListItem, b: PListItem) -> PListItem { todo!() }
pub fn ListAddItem(o: PList, i: PListItem) -> PListItem { todo!() }
pub fn ListAdd(o: PList, Key: l_text, Data: l_ptr, FreeData: Option<fn(l_ptr)>) -> PListItem { todo!() }
pub fn ListRemoveItemEx(o: PList, i: PListItem) -> char { 0 }
pub fn ListRemoveItem(o: PList, i: PListItem) -> char { 0 }
pub fn ListAtItem(o: PList, Index: l_ulong) -> PListItem { todo!() }
pub fn ListAt(o: PList, Index: l_ulong) -> *mut () { todo!() }
pub fn ListKeyItem(o: PList, Key: l_text) -> PListItem { todo!() }
pub fn ListKey(o: PList, Key: l_text) -> *mut () { todo!() }
pub fn ListKeyCaseItem(o: PList, Key: l_text) -> PListItem { todo!() }
pub fn ListKeyCase(o: PList, Key: l_text) -> *mut () { todo!() }
pub fn ListFoundItem(o: PList, Data: l_ptr) -> PListItem { todo!() }
pub fn ListFoundIndex(o: PList, Data: l_ptr) -> l_ulong { 0 }
pub fn ListOrderByData(o: PList, comparator: Option<fn(l_ptr, l_ptr) -> l_long>) -> char { 0 }
pub fn ListOrderByItem(o: PList, comparator: Option<fn(PListItem, PListItem) -> l_long>) -> char { 0 }
pub fn NewList() -> PList { todo!() }
pub fn FreeList(o: PList) {}
pub fn KickList(o: PList) {}
