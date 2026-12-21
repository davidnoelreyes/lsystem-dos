// Rust translation of include/iodlg.h (oZone GUI, trunk r248)
pub type l_text = *const u8;
pub type l_ulong = u32;
pub type l_bool = i32;
pub type PApplication = *mut ();
pub type PList = *mut ();
pub type PFileInfo = *mut ();
pub type PListview = *mut ();
pub type PTreeView = *mut ();
pub type PDirview = *mut TDirview;
pub type PFileTypes = *mut TFileTypes;
pub type PTreeDirview = *mut TTreeDirview;
pub type PDirviewItem = *mut TDirviewItem;
pub type PTreeDirviewItem = *mut TTreeDirviewItem;

pub struct TFileTypes {
    pub Title: l_text,
    pub Extentions: PList,
    pub Next: PFileTypes,
}
pub struct TDirview {
    pub o: PListview,
    pub Directory: l_text,
    pub Flags: l_ulong,
    pub Extentions: PList,
    pub Dir: PFileInfo,
}
pub struct TDirviewItem {
    pub o: PListview,
    pub f: PFileInfo,
}
pub struct TTreeDirview {
    pub o: PTreeView,
    pub Msg: l_ulong,
    pub Linked: PDirview,
}
pub struct TTreeDirviewItem {
    pub o: TTreeItem_,
    pub f: PFileInfo,
}
pub struct TTreeItem_;

pub const DVF_NOPARICON: l_ulong = 0x00000001;
pub const DVF_MULTISELECT: l_ulong = 0x00000002;
pub const DVF_PREDRAG: l_ulong = 0x00000004;
pub const DVF_ORDERBYNAME: l_ulong = 0x00000008;
pub const DVF_ORDERBYSIZE: l_ulong = 0x00000010;
pub const DVF_ORDERBYMTIME: l_ulong = 0x00000020;
pub const DVF_ORDERBYCTIME: l_ulong = 0x00000040;
pub const DVF_ORDERBYATIME: l_ulong = 0x00000080;
pub const MSG_IODLG_ITEMFILE_VAL: l_ulong = 0xFFFF5100;
pub const MSG_IODLG_ITEMFILE_SEL: l_ulong = 0xFFFF5102;
pub const MSG_IODLG_OPENPARENT: l_ulong = 0xFFFF5104;
pub const MSG_IODLG_BOX_OK: l_ulong = 0xFFFF5105;
pub const MSG_IODLG_ITEMFILE_MENU: l_ulong = 0xFFFF5106;
pub const MSG_IOMENU_OPEN: l_ulong = 0xFFFF5108;
pub const MSG_IOMENU_PROPERTIES: l_ulong = 0xFFFF5109;
pub const MSG_IOMENU_DELETE: l_ulong = 0xFFFF510A;
pub const MSG_IOMENU_COPY: l_ulong = 0xFFFF510B;
pub const MSG_IOMENU_CUT: l_ulong = 0xFFFF510C;
pub const MSG_IOMENU_PASTE: l_ulong = 0xFFFF510D;
pub const MSG_IODLG_NEWDIR: l_ulong = 0xFFFF510E;
pub const MSG_IOMENU_RENAME: l_ulong = 0xFFFF510F;
pub const MSG_TREEVIEW_ITEM: l_ulong = 0xFFFF5110;
pub const MSG_TREEVIEW_ITEM_MENU: l_ulong = 0xFFFF5111;
pub const MSG_TREEVIEW_EXPEND: l_ulong = 0xFFFF5112;
pub const IOBOX_SAVE: l_ulong = 0x00000001;
pub const IOBOX_OPEN: l_ulong = 0x00000002;

pub fn DIRVIEW(o: *mut TDirview) -> *mut TDirview { o }
pub fn DIRVIEWITEM(o: *mut TDirviewItem) -> *mut TDirviewItem { o }
pub fn TREEDIRVIEW(o: *mut TTreeDirview) -> *mut TTreeDirview { o }
pub fn TREEDIRVIEWITEM(o: *mut TTreeDirviewItem) -> *mut TTreeDirviewItem { o }
pub fn IOBox(Title: l_text, Flags: l_ulong, Dir: l_text, Types: PFileTypes, FExists: l_bool) -> l_text { todo!() }
pub fn CreateDirview(App: PApplication, r: TRect_, dir: l_text, Extentions: PList, Flags: l_ulong) -> PDirview { todo!() }
pub fn DirviewOpenDirectory(o: PDirview, dir: l_text) {}
pub fn TreeDirViewOpenDir(o: PTreeDirview, dir: l_text) {}
pub fn GenerateFileRefs(f: PFileInfo) -> PList { todo!() }
pub fn CollectFilesFromRef(l: PList) -> PList { todo!() }
pub fn CopyFilesFromList(l: PList, Dest: l_text) {}
pub fn DeleteFilesFromList(l: PList) {}
pub fn FreeFileTypes(o: PFileTypes) {}
pub fn NewFileTypes(Title: l_text, txtexts: l_text, Next: PFileTypes) -> PFileTypes { todo!() }
pub fn CreateTreeDirview(App: PApplication, r: TRect_) -> PTreeDirview { todo!() }
