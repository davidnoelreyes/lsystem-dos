// Rust translation of include/list.h (oZone GUI, trunk r248)

pub type PBListItem = *mut TBListItem;
pub type PBList = *mut TBList;
pub type PSListItem = *mut TSListItem;
pub type PSList = *mut TBList;
pub type PListItem = *mut TListItem;

pub struct TBListItem {
    pub Next: PBListItem,
    pub Prev: PBListItem,
}

pub struct TSListItem {
    pub o: TBListItem,
    pub Data: *mut (),
}

pub struct TBList {
    pub Last: PBListItem,
}

pub struct TListItem {
    pub Next: PListItem,
    pub Prev: PListItem,
    pub Data: *mut (),
    pub FreeData: Option<fn() -> void>,
}

pub struct TList {
    pub Last: PListItem,
    pub Current: PListItem,
}

pub fn BListRemoveItemEx(o: PBList, i: PBListItem) {}
pub fn SListAdd(o: PBList, Data: *mut ()) -> PSListItem { todo!() }
pub fn BListAddItem(o: PBList, i: PBListItem) -> PBListItem { i }
pub fn FreeSList(o: PBList, FreeData: Option<fn() -> void>) {}
pub fn NewBList() -> PBList { todo!() }
pub fn SListFoundItem(o: PBList, Data: *mut ()) -> PSListItem { todo!() }

pub fn NewListItemEx(Key: l_text, Data: *mut (), FreeData: Option<fn() -> void>, DataType: l_ulong, DataSize: l_ulong) -> PListItem { todo!() }
pub fn NewListItem(Key: l_text, Data: *mut (), FreeData: Option<fn() -> void>) -> PListItem { todo!() }
pub fn ListAddItem(o: PList, i: PListItem) -> PListItem { i }
pub fn ListAdd(o: PList, Key: l_text, Data: *mut (), FreeData: Option<fn() -> void>) -> PListItem { todo!() }
pub fn ListRemoveItem(o: PList, i: PListItem) -> char { 0 }
pub fn ListAtItem(o: PList, Index: l_ulong) -> PListItem { todo!() }
pub fn ListAt(o: PList, Index: l_ulong) -> *mut () { todo!() }
pub fn ListKeyItem(o: PList, Key: l_text) -> PListItem { todo!() }
pub fn ListKey(o: PList, Key: l_text) -> *mut () { todo!() }
pub fn ListKeyCaseItem(o: PList, Key: l_text) -> PListItem { todo!() }
pub fn ListKeyCase(o: PList, Key: l_text) -> *mut () { todo!() }
pub fn ListFoundItem(o: PList, Data: *mut ()) -> PListItem { todo!() }
pub fn NewList() -> PList { todo!() }
pub fn ListFoundIndex(o: PList, Data: *mut ()) -> l_ulong { 0 }
pub fn ListAddItemBefore(o: PList, i: PListItem, b: PListItem) -> PListItem { i }
pub fn ListRemoveItemEx(o: PList, i: PListItem) -> char { 0 }
pub fn ListOrderByData(o: PList, comparator: Option<fn(*mut (), *mut ())>) -> char { 0 }
pub fn ListOrderByItem(o: PList, comparator: Option<fn(PListItem, PListItem)>) -> char { 0 }
pub fn FreeList(o: PList) {}
