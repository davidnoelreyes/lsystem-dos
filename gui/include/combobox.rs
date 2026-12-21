// Rust translation of include/combobox.h (oZone GUI, trunk r248)
pub type l_text = *const u8;
pub type l_ulong = u32;
pub type l_uchar = u8;
pub type PApplication = *mut ();
pub type TRect = *mut ();
pub type PIcon = *mut ();

pub struct TWidget;
pub type PList = *mut ();
pub type PListviewItem = *mut ();
pub struct TCombobox;
pub type PCombobox = *mut TCombobox;

pub fn COMBOBOX(o: *mut TCombobox) -> *mut TCombobox { o }

pub struct TCombobox {
    pub o: TWidget,
    pub Items: PList,
    pub Selected: PListviewItem,
    pub State: l_uchar,
    pub OnUpdate: l_ulong,
}

pub fn NewComboBox(App: PApplication, r: TRect, OnUpdate: l_ulong) -> PCombobox { todo!() }
pub fn ComboboxAddItem(o: PCombobox, Caption: l_text, Icon: PIcon) {}
pub fn ComboboxItemIndex(o: PCombobox, a: PListviewItem) -> l_ulong { 0 }
pub fn ComboboxSelectIndex(o: PCombobox, Index: l_ulong) {}
pub fn ComboboxSelectItem(o: PCombobox, p: PListviewItem) {}
