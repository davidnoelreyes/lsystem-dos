// Rust translation of include/tabbook.h (oZone GUI, trunk r248)
pub type l_text = *const u8;
pub type l_ulong = u32;
pub type p_bitmap = *mut ();
pub type PApplication = *mut ();
pub type TRect = TRect_;

pub struct TWidget;
pub type PTab = *mut TTab;
pub type PTabBook = *mut TTabBook;

pub struct TTab {
    pub o: TWidget,
    pub Title: l_text,
    pub Icon: p_bitmap,
    pub BtCache: TRect,
}
pub struct TTabBook {
    pub o: TWidget,
    pub Current: PTab,
    pub Max: l_ulong,
    pub Pos: l_ulong,
    pub Flags: l_ulong,
}

pub const TBF_LDWN: l_ulong = 0x01;
pub const TBF_RDWN: l_ulong = 0x02;

pub fn TAB(o: *mut TTab) -> *mut TTab { o }
pub fn TABBOOK(o: *mut TTabBook) -> *mut TTabBook { o }
pub fn CreateTabBook(App: PApplication, r: TRect) -> PTabBook { todo!() }
pub fn TabBookAddTab(o: PTabBook, Title: l_text, Icon: p_bitmap) -> PTab { todo!() }
pub fn TabBookDisposeTab(o: PTabBook, t: PTab) {}
pub fn TabBookRemoveTab(o: PTabBook, t: PTab) {}
pub fn TabBookSelectTab(o: PTabBook, t: PTab) {}
