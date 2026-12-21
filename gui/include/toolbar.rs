// Rust translation of include/toolbar.h (oZone GUI, trunk r248)
pub type l_text = *const u8;
pub type l_ulong = u32;
pub type l_bool = i32;
pub type p_bitmap = *mut ();
pub type PApplication = *mut ();
pub type TRect = TRect_;
pub type PList = *mut ();
pub type PButton = *mut ();
pub type PToolbar = *mut TToolbar;
pub type PToolbarItem = *mut TToolbarItem;

pub struct TWidget;
pub struct TToolbar {
    pub o: TWidget,
    pub Items: PList,
}
pub struct TToolbarItem {
    pub Caption: l_text,
    pub Icon: p_bitmap,
    pub Message: l_ulong,
    pub Flags: l_ulong,
    pub BufAbs: TRect,
    pub Button: PButton,
}

pub const TI_DISABLED: l_ulong = 0x00000001;
pub const TI_TEXTUNDERICON: l_ulong = 0x00000002;

pub fn TOOLBAR(o: *mut TToolbar) -> *mut TToolbar { o }
pub fn TOOLBARITEM(o: *mut TToolbarItem) -> *mut TToolbarItem { o }
pub fn CreateToolbar(App: PApplication, r: TRect) -> PToolbar { todo!() }
pub fn ToolbarRemoveItem(b: PToolbar, i: PToolbarItem) {}
pub fn ToolbarAddItem(b: PToolbar, i: PToolbarItem) {}
pub fn CreateToolbarItem(Caption: l_text, Icon: p_bitmap, Message: l_ulong, Flags: l_ulong) -> PToolbarItem { todo!() }
pub fn ToolbarItemEnable(t: PToolbar, p: PToolbarItem) {}
pub fn ToolbarItemDisable(t: PToolbar, p: PToolbarItem) {}
