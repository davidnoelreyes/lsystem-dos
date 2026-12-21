// Rust translation of include/treeview.h (oZone GUI, trunk r248)
pub type l_text = *const u8;
pub type l_char = i8;
pub type l_ulong = u32;
pub type l_bool = i32;
pub type p_bitmap = *mut ();
pub type PApplication = *mut ();
pub type PWidgetClass = *mut ();
pub type PWidget = *mut ();
pub type PIcon = *mut ();
pub type PEvent = *mut ();

pub struct TWidget;
pub type TRect = TRect_;
pub struct TPoint_ { pub x: l_int, pub y: l_int }
pub struct TRect_ { pub a: TPoint_, pub b: TPoint_ }

pub type PTreeItem = *mut TTreeItem;
pub type PTreeviewItem = *mut TTreeItem;

pub struct TTreeItem {
    pub Caption: l_text,
    pub Key: l_text,
    pub Flags: l_char,
    pub Icon: PIcon,
    pub BufAbs: TRect_,
    pub GenerateSubs: Option<fn(PTreeItem)>,
    pub FreeEx: Option<fn(PTreeviewItem)>,
    pub Last: PTreeItem,
    pub Next: PTreeItem,
    pub Prev: PTreeItem,
    pub Parent: PTreeItem,
}
pub struct TTreeView {
    pub o: TWidget,
    pub Items: PTreeItem,
    pub Sel: PTreeItem,
    pub OnSelMsg: l_ulong,
    pub OnMenuMsg: l_ulong,
    pub Flags: l_ulong,
    pub DragItem: PTreeItem,
    pub ItemStartDrag: Option<fn(PWidget)>,
    pub ItemDropAccept: Option<fn(PWidget, PWidget, PTreeItem, l_ulong, *mut (), l_ulong, l_ulong) -> l_bool>,
    pub ItemDragBeforeDrop: Option<fn(PWidget, PWidget, PTreeItem, *mut (), l_ulong, l_ulong)>,
    pub ItemDropData: Option<fn(PWidget, PWidget, PTreeItem, *mut (), l_ulong, l_ulong)>,
    pub ItemDragAfterDrop: Option<fn(PWidget, PWidget, PTreeItem, *mut (), l_ulong, l_ulong)>,
}

pub const TIF_EXPENDED: l_char = 0x01;
pub const TIF_SELECTED: l_char = 0x02;
pub const TIF_FREEICON: l_char = 0x04;
pub const TIF_FREEARGS: l_char = 0x08;
pub const TVF_DRAWPLUSMINUS: l_ulong = 0x1;
pub const TVF_DRAWICONS: l_ulong = 0x2;
pub const TVF_ALLOWDRAG: l_ulong = 0x4;

pub fn TREEVIEWITEM(o: *mut TTreeItem) -> *mut TTreeItem { o }
pub fn TREEVIEW(o: *mut TTreeView) -> *mut TTreeView { o }
pub fn CreateTreeView(App: PApplication, r: TRect_, OnSelMsg: l_ulong) -> PTreeView_ { todo!() }
pub fn EmptySubTreeItems(o: PTreeItem) {}
pub fn AddTreeItem(o: PTreeItem, Caption: l_text, Key: l_text, Icon: PIcon, GenerateSubs: Option<fn(PTreeItem)>) -> PTreeItem { todo!() }
pub fn TreeviewExpendItem(o: PTreeView, i: PTreeItem) {}
pub fn TreeviewUnExpendItem(o: PTreeView, i: PTreeItem) {}
pub fn TreeViewRenameItemBox(t: PTreeView, i: PTreeItem) -> l_text { todo!() }
pub fn TreeViewRenameItem(t: PTreeView, i: PTreeItem, Caption: l_text) {}
pub fn TreeViewDeleteItem(o: PTreeView, i: PTreeItem) {}
pub fn TreeViewSelectItem(o: PTreeView, i: PTreeItem) {}
pub fn TreeviewScrollBarRecalculate(o: PTreeView) {}
pub fn InitTreeView(b: PTreeView, Class: PWidgetClass, App: PApplication, r: TRect_, OnSelMsg: l_ulong) -> PTreeView { todo!() }
pub fn TreeViewEventHandler(o: PWidget, Ev: PEvent) -> l_bool { false }
pub fn TreeviewAddItem(Parent: PTreeItem, i: PTreeItem) {}
pub fn TreeviewInitItem(i: PTreeItem, Caption: l_text, Key: l_text, Icon: PIcon, GenerateSubs: Option<fn(PTreeItem)>, FreeEx: Option<fn(PTreeviewItem)>) -> PTreeItem { todo!() }
