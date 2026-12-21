// Rust translation of src/xlib/iodlg.c (oZone GUI, trunk r248)
// Large file: IOBox, Dirview, file management dialogs

pub type l_ulong = u32;
pub type l_text = *const u8;
pub type l_int = i32;
pub type l_bool = i32;
pub type p_bitmap = *mut ();
pub type PWidget = *mut TWidget;
pub type PEvent = *mut ();
pub type PFileInfo = *mut ();
pub type PFileTypes = *mut TFileTypes;
pub type PDirview = *mut TDirview;
pub type PTreeView = *mut TTreeView;
pub type PListviewItem = *mut TListviewItem;

pub struct TWidget;
pub struct TRect { pub a: TPoint_, pub b: TPoint_ }
pub struct TPoint_ { pub x: l_int, pub y: l_int }

pub struct TFileTypes {
    pub Next: PFileTypes,
    pub Name: l_text,
}

pub struct TDirview {
    pub Items: PListviewItem,
    pub Sel: PListviewItem,
}

pub const AppVersion: l_ulong = ULONG_ID(0, 0, 0, 1);
pub static AppName: [l_char; 6] = *b"iodlg";

pub static mut IODlgClass: PWidgetClass = todo!();

pub fn AppVersionHandler(o: PWidget, Ev: PEvent) -> l_bool { false }
pub fn IOBox(App: PApplication, r: TRect, Flags: l_ulong) -> PWidget { todo!() }
pub fn CreateDirview(App: PApplication, r: TRect) -> PWidget { todo!() }
pub fn DirviewOpenDirectory(o: PDirview, dir: l_text) {}
pub fn DirviewRefreshData(o: PDirview) {}
pub fn DirviewCollectSelectedFiles(o: PDirview) -> PList { todo!() }
pub fn DirviewGetSelectedFiles(o: PDirview) -> PList { todo!() }
pub fn format_size(size: l_ulong) -> l_text { todo!() }
pub fn DirviewAddItem(o: PDirview, f: PFileInfo) -> PDirviewItem { todo!() }
pub fn DirviewItemFree(o: PDirviewItem) {}
pub fn DirviewItemStartDrag(o: PWidget) {}
pub fn DirviewItemDropAccept(o: PWidget, Caller: PWidget, Item: PListviewItem, Type: l_ulong, Data: *mut (), SupportedMethods: l_ulong, Method: *mut l_ulong) -> l_bool { false }
pub fn DirviewItemDragBeforeDrop(o: PWidget, Dest: PWidget, Item: PListviewItem, Data: *mut (), Type: l_ulong, Method: l_ulong) -> l_bool { false }
pub fn DirviewItemDragAfterDrop(o: PWidget, Dest: PWidget, Item: PListviewItem, Type: l_ulong, Method: l_ulong) {}
pub fn TreeviewDropAccept(o: PWidget, Caller: PWidget, Type: l_ulong, Data: *mut (), SupportedMethods: l_ulong, Method: *mut l_ulong) -> l_bool { false }
pub fn TreeviewDragBeforeDrop(o: PWidget, Dest: PWidget, Data: *mut (), Type: l_ulong, Method: l_ulong) -> l_bool { false }
pub fn TreeviewDropData(o: PWidget, Caller: PWidget, Data: *mut (), Type: l_ulong, Method: l_ulong) {}
pub fn TreeviewDragAfterDrop(o: PWidget, Dest: PWidget, Data: *mut (), Type: l_ulong, Method: l_ulong) {}
pub fn MenuEventHandler(o: PWidget, Ev: PEvent) -> l_bool { false }
pub fn LibMain(argc: l_int, argv: l_text) -> l_bool { true }
pub fn Close() {}