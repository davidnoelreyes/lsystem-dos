// Rust translation of include/listbox.h (oZone GUI, trunk r248)
pub type l_text = *const u8;
pub type l_bool = i32;
pub type l_int = i32;
pub type l_ulong = u32;
pub type l_ptr = *mut ();
pub type p_bitmap = *mut ();
pub type PApplication = *mut ();
pub type TRect = TRect_;

pub struct TWidget;
pub type PList = *mut ();
pub type PListboxItem = *mut TListboxItem;
pub type PListboxRow = *mut TListboxRow;
pub type PListbox = *mut TListbox;

pub struct TListboxItem {
    pub Caption: l_text,
    pub Icon: p_bitmap,
    pub State: l_bool,
    pub Offset: l_int,
}
pub struct TListboxRow {
    pub ItemList: PList,
    pub State: l_bool,
    pub BufAbs: TRect,
    pub Data: l_ptr,
    pub Icon: p_bitmap,
    pub AddItem: Option<fn(PListboxRow, l_int, l_text) -> PListboxItem>,
}
pub struct TListbox {
    pub o: TWidget,
    pub RowList: PList,
    pub SelectedRow: PListboxRow,
    pub AddRow: Option<fn(PListbox, l_ptr) -> PListboxRow>,
    pub AddItem: Option<fn(PListbox, l_text, *mut (), p_bitmap) -> PListboxItem>,
    pub AddSeperator: Option<fn(PListbox) -> PListboxItem>,
    pub OnSelect: l_ulong,
    pub OnValidate: l_ulong,
}

pub fn LISTBOX(o: *mut TListbox) -> *mut TListbox { o }
pub fn CreateListbox(App: PApplication, r: TRect) -> PListbox { todo!() }
