// Rust translation of include/listview.h (oZone GUI, trunk r248)
pub type l_text = *const u8;
pub type l_ulong = u32;
pub type l_int = i32;
pub type l_uchar = u8;
pub type l_bool = i32;
pub type p_bitmap = *mut ();
pub type PApplication = *mut ();
pub type PWidgetClass = *mut ();
pub type PWidget = *mut ();
pub type PIcon = *mut ();
pub type PEvent = *mut ();
pub type PList = *mut ();
pub type PListview = *mut TListview;
pub type PListviewItem = *mut TListviewItem;
pub type PListviewCol = *mut TListviewCol;

pub struct TWidget;
pub struct TScrollWidget;
pub type TRect = TRect_;
pub struct TPoint_ { pub x: l_int, pub y: l_int }
pub struct TRect_ { pub a: TPoint_, pub b: TPoint_ }

pub struct TListviewItem {
    pub Caption: l_text,
    pub ColumsData: PList,
    pub Icon: PIcon,
    pub BufAbs: TRect_,
    pub BufTop: TRect_,
    pub RLabel: TRect_,
    pub RIcon: TRect_,
    pub RChk: TRect_,
    pub Flags: l_ulong,
}
pub const LVI_SELECTED: l_ulong = 0x01;
pub const LVI_CHKDISABLE: l_ulong = 0x04;
pub const LVI_CHECKED: l_ulong = 0x08;
pub struct TListviewCol {
    pub Caption: l_text,
    pub Icon: PIcon,
    pub Width: l_int,
    pub Flags: l_ulong,
    pub Comparator: Option<fn(PListviewItem, PListviewItem) -> l_int>,
}
pub struct TListview {
    pub o: TScrollWidget,
    pub Items: PList,
    pub Colums: PList,
    pub TopItem: PListviewItem,
    pub LPointed: PListviewItem,
    pub OnSelMsg: l_ulong,
    pub OnValMsg: l_ulong,
    pub OnRClkMsg: l_ulong,
    pub Flags: l_ulong,
    pub Style: l_uchar,
    pub SelColum: PListviewCol,
    pub DragItem: PListviewItem,
    pub ItemStartDrag: Option<fn(PWidget)>,
    pub ItemDropAccept: Option<fn(PWidget, PWidget, PListviewItem, l_ulong, *mut (), l_ulong, l_ulong) -> l_bool>,
    pub ItemDragBeforeDrop: Option<fn(PWidget, PWidget, PListviewItem, *mut (), l_ulong, l_ulong)>,
    pub ItemDropData: Option<fn(PWidget, PWidget, PListviewItem, *mut (), l_ulong, l_ulong)>,
    pub ItemDragAfterDrop: Option<fn(PWidget, PWidget, PListviewItem, *mut (), l_ulong, l_ulong)>,
}

pub const LVS_ICONS: l_uchar = 0x00;
pub const LVS_LIST: l_uchar = 0x01;
pub const LVS_MOSC: l_uchar = 0x02;
pub const LVF_MULTISELECT: l_ulong = 0x0001;
pub const LVF_ALLOWDRAG: l_ulong = 0x0040;
pub const LVF_ORDER: l_ulong = 0x0002;
pub const LVF_CHECKBOXES: l_ulong = 0x0004;
pub const LVF_DRAWICONS: l_ulong = 0x0008;
pub const LVF_COLUMS: l_ulong = 0x0010;
pub const LVF_COLRESIZE: l_ulong = 0x0020;
pub const LVF_ENDODRAG: l_ulong = 0x1000;
pub const LVF_POINTDOWN: l_ulong = 0x2000;
pub const LVF_SIZINGCOL: l_ulong = 0x4000;
pub const LVF_HAVESELECT: l_ulong = 0x8000;

pub fn LISTVIEW(w: *mut TListview) -> *mut TListview { w }
pub fn LISTVIEWITEM(w: *mut TListviewItem) -> *mut TListviewItem { w }
pub fn LISTVIEWCOL(w: *mut TListviewCol) -> *mut TListviewCol { w }
pub fn CreateListview(App: PApplication, r: TRect_, CaptionColumName: l_text, Style: l_uchar, Flags: l_ulong) -> PListview { todo!() }
pub fn InitListview(p: PListview, Class: PWidgetClass, App: PApplication, r: TRect_, CaptionColumName: l_text, Style: l_uchar, Flags: l_ulong) -> PListview { todo!() }
pub fn ListviewAddItem(o: PListview, Caption: l_text, Icon: PIcon) -> PListviewItem { todo!() }
pub fn ListviewInitItem(p: PListviewItem, Caption: l_text, Icon: PIcon) -> PListviewItem { todo!() }
pub fn ListviewItemPushCol(p: PListviewItem, Text: l_text) {}
pub fn FreeListviewItem(p: PListviewItem) {}
pub fn ListviewRemoveAllItems(o: PListview) {}
pub fn ListviewEventHandler(o: PWidget, Ev: PEvent) -> l_bool { false }
pub fn GetSelectedItem(o: PListview) -> PListviewItem { todo!() }
pub fn ListviewSelectItem(o: PListview, p: PListviewItem, Scroll: l_bool, Multi: l_bool) {}
pub fn ListviewSelectIndex(o: PListview, Index: l_ulong, Scroll: l_bool, Multi: l_bool) {}
pub fn ListviewSelectItemAndTell(o: PListview, p: PListviewItem, Scrol: l_bool, Multi: l_bool) {}
pub fn ListviewItemIndex(o: PListview, a: PListviewItem) -> l_ulong { 0 }
pub fn GetSelectedListItem(o: PListview) -> PList { todo!() }
pub fn ListviewRenameItemBox(o: PListview, a: PListviewItem) -> l_text { todo!() }
pub fn ListviewItemRemoveItem(o: PListview, p: PListviewItem) {}
pub fn ListviewCountSelectedFiles(o: PListview) -> l_ulong { 0 }
pub fn ListviewGetItemUnderPoint(o: PListview, p: TPoint_) -> PListviewItem { todo!() }
pub fn ListviewEstimateHeight(Items: PList) -> l_ulong { 0 }
pub fn ListviewAddColum(p: PListview, Caption: l_text, Icon: PIcon, Width: l_int, Flags: l_ulong) {}
pub fn ListviewSetColSize(p: PListview, col: l_int, Width: l_ulong) {}
pub fn ListviewItemSetColCaption(p: PListviewItem, col: l_int, Caption: l_text) {}
pub fn ListviewUpdateScrollbars(o: PListview) {}
pub static mut ListviewClass: PWidgetClass = todo!();
pub fn ListviewFree(o: PWidget) {}
pub fn ListviewUpdateAndReDraw(o: PListview) {}
pub fn ListviewCalculateMax(o: PWidget) {}
pub fn ListviewScrollTo(o: PListview, i: PListviewItem) -> l_bool { false }
