// Rust translation of include/menu.h (oZone GUI, trunk r248)
pub type l_text = *const u8;
pub type l_ulong = u32;
pub type l_char = i8;
pub type p_bitmap = *mut ();
pub type PApplication = *mut ();
pub type TPoint = TPoint_;
pub type TRect = TRect_;

pub struct TWidget;
pub type PMenu = *mut TMenu;
pub type PMenuItem = *mut TMenuItem;
pub type PMenuView = *mut TMenuView;

pub struct TMenu {
    pub Items: PMenuItem,
    pub Current: PMenuItem,
}
pub struct TMenuItem {
    pub Caption: l_text,
    pub Name: l_text,
    pub Icon: p_bitmap,
    pub Message: l_ulong,
    pub State: l_char,
    pub Flags: l_ulong,
    pub Next: PMenuItem,
    pub SubMenu: PMenu,
    pub BufAbs: TRect,
    pub Args: *mut (),
    pub FreeArgs: Option<fn(*mut ())>,
    pub GenerateSubMenu: Option<fn(PMenuItem, *mut ())>,
}
pub struct TMenuView {
    pub o: TWidget,
    pub Style: l_char,
    pub Menu: PMenu,
    pub Child: PMenuView,
    pub Parent: PMenuView,
    pub Flags: l_ulong,
    pub MsgDest: PWidget_,
}
pub type PWidget_ = *mut ();

pub const MIF_FREEICON: l_ulong = 0x08;
pub const MenuViewStyleHorizontal: l_char = 0x00;
pub const MenuViewStyleVertical: l_char = 0x01;
pub const MNF_DISPOSEONEVENT: l_ulong = 0x01;
pub const MVF_FREEMENU: l_ulong = 0x02;
pub const MI_DISABLE: l_ulong = 0x01;

pub fn PopUpMenu(App: PApplication, p: TPoint, M: PMenu, MsgDest: PWidget_, Options: l_ulong) -> PMenuView { todo!() }
pub fn PopUpMenuWait(App: PApplication, p: TPoint, M: PMenu, Options: l_ulong) -> l_ulong { 0 }
pub fn CreateMenuView(App: PApplication, r: TRect, M: PMenu, S: l_char, F: l_ulong) -> PMenuView { todo!() }
pub fn NewMenu(Itm: PMenuItem) -> PMenu { todo!() }
pub fn NewMenuItem(Caption: l_text, Icon: p_bitmap, Message: l_ulong, Flags: l_ulong, SubMenu: PMenu, Nxt: PMenuItem) -> PMenuItem { todo!() }
pub fn NewMenuItemEx(Caption: l_text, Icon: p_bitmap, Message: l_ulong, Flags: l_ulong, SubMenu: PMenu, GenerateSubMenu: Option<fn(PMenuItem, *mut ())>, Args: *mut (), Nxt: PMenuItem) -> PMenuItem { todo!() }
pub fn NewMenuItemSeparator(Next: PMenuItem) -> PMenuItem { todo!() }
pub fn AddMenuItemEx(m: PMenu, Caption: l_text, Icon: p_bitmap, Message: l_ulong, Flags: l_ulong, SubMenu: PMenu, GenerateSubMenu: Option<fn(PMenuItem, *mut ())>, Args: *mut ()) -> PMenuItem { todo!() }
pub fn AddMenuItem(m: PMenu, Caption: l_text, Icon: p_bitmap, Message: l_ulong, Flags: l_ulong, SubMenu: PMenu) -> PMenuItem { todo!() }
pub fn AddMenuItemSeparator(m: PMenu) -> PMenuItem { todo!() }
pub fn DuplicateMenuItem(i: PMenuItem) -> PMenuItem { todo!() }
pub fn DuplicateMenu(m: PMenu) -> PMenu { todo!() }
pub fn FreeMenu(o: PMenu) {}
