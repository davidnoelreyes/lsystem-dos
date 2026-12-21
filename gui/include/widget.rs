// Rust translation of include/widget.h (oZone GUI, trunk r248)

pub type l_long = i32;
pub type l_int = i32;
pub type l_bool = i32;
pub type l_ulong = u32;
pub type l_text = *const u8;
pub type l_ptr = *mut ();

pub type PiWidget = *mut TiWidget;
pub type PWidget = *mut TWidget;
pub type PWidgetClass = *mut TWidgetClass;

pub struct TPropType {
    pub Id: l_ulong,
    pub Duplicate: Option<fn(*mut ()) -> *mut ()>,
    pub Free: Option<fn(*mut ())>,
    pub Write: Option<fn(*mut (), *mut ())>,
    pub Read: Option<fn(*mut ()) -> *mut ()>,
}
pub type PPropType = *mut TPropType;

pub struct TWidgetProp {
    pub Type: PPropType,
    pub Extra: *mut (),
    pub FreeExtra: Option<fn(*mut ())>,
}
pub type PWidgetProp = *mut TWidgetProp;

pub struct TWidgetPropFlag {
    pub Value: l_ulong,
    pub Name: l_text,
    pub Description: l_text,
}
pub type PWidgetPropFlag = *mut TWidgetPropFlag;

pub struct TWidgetClass {
    pub Id: l_ulong,
    pub Parent: PWidgetClass,
    pub Flags: l_ulong,
    pub StdCreate: Option<fn(*mut TApplication, TRect) -> PWidget>,
    pub GetDefault: Option<fn(l_text) -> *mut ()>,
    pub SetRProp: Option<fn(PWidget, l_text, *mut (), l_bool) -> l_bool>,
    pub GetRProp: Option<fn(PWidget, l_text) -> *mut ()>,
}

pub struct TiWidget {
    pub Name: l_text,
    pub Class: PWidgetClass,
    pub r: TRect,
    pub Properties: PList,
    pub Last: PiWidget,
    pub Next: PiWidget,
    pub Prev: PiWidget,
    pub Parent: PiWidget,
}

pub struct TWidget {
    pub Class: PWidgetClass,
    pub Relative: TRect,
    pub Absolute: TRect,
    pub DrawAbsolute: TRect,
    pub ChildArea: TRect,
    pub ChildDrawAbs: TRect,
    pub Prev: PWidget,
    pub Next: PWidget,
    pub Last: PWidget,
    pub Parent: PWidget,
    pub BackgroundColor: l_long,
    pub Flags: l_ulong,
    pub AppOwner: PApplication,
    pub MessageBuffer: l_ulong,
    pub EventHandler: Option<fn(PWidget, PEvent) -> l_bool>,
    pub AppEvHdl: Option<fn(PWidget, PEvent) -> l_bool>,
    pub Refresh: Option<fn(PWidget, PRect, PList, p_bitmap, PPoint)>,
    pub Draw: Option<fn(PWidget, p_bitmap, PRect)>,
    pub FreeEx: Option<fn(PWidget)>,
    pub Setup: Option<fn(PWidget)>,
    pub Insert: Option<fn(PWidget, PWidget)>,
    pub Remove: Option<fn(PWidget, PWidget)>,
    pub SetFirstEx: Option<fn(PWidget, PWidget)>,
    pub FocusBack: PWidget,
    pub ToolTip: ToolTipFunc,
    pub DropAccept: Option<fn(PWidget, PWidget, l_ulong, *mut (), l_ulong, l_ulong) -> l_bool>,
    pub DragBeforeDrop: Option<fn(PWidget, PWidget, *mut (), l_ulong, l_ulong)>,
    pub DropData: Option<fn(PWidget, PWidget, *mut (), l_ulong, l_ulong)>,
    pub DragAfterDrop: Option<fn(PWidget, PWidget, *mut (), l_ulong, l_ulong)>,
    pub Name: l_text,
    pub Reserved: [l_long; 4],
}

pub enum ToolTipFunc {
    Text(l_text),
    Func(fn(PWidget, TPoint) -> l_text),
}

pub struct TToolTip {
    pub o: TWidget,
    pub Text: l_text,
}

pub struct TSpliter {
    pub o: TWidget,
    pub Mode: l_byte,
    pub Moving: l_bool,
}

pub const MSG_NONE: l_int = 0x00;
pub const MSG_MSGCANCEL: l_int = 0x01;

pub const WFVisible: l_ulong = 0x00000001;
pub const WFForceBuffer: l_ulong = 0x00000002;
pub const WFForceNonBuffer: l_ulong = 0x00000004;
pub const WFFocused: l_ulong = 0x00000008;
pub const WFFocusable: l_ulong = 0x00000010;
pub const WFOnTop: l_ulong = 0x00000020;
pub const WFSelectable: l_ulong = 0x00000040;
pub const WFSelected: l_ulong = 0x00000080;
pub const WF_TOOLTIPFUNC: l_ulong = 0x00000100;
pub const WF_DRAGFOCUS: l_ulong = 0x00000200;
pub const WFExecuting: l_ulong = 0x80000000;
pub const WF_AUTORESIZE: l_ulong = 0x00100000;
pub const WF_FIXEDWIDTH: l_ulong = 0x00200000;
pub const WF_FIXEDHEIGHT: l_ulong = 0x00400000;
pub const WF_MAGNETRIGHT: l_ulong = 0x00800000;
pub const WF_MAGNETBOTTOM: l_ulong = 0x01000000;

pub const WEvMouse: l_ulong = 0xFFFF1000;
pub const WEvKeyboard: l_ulong = 0xFFFF2000;
pub const WEvNotify: l_ulong = 0xFFFF4000;
pub const WEvMouseOther: l_ulong = 0x100;
pub const WEvMouseUp: l_ulong = 0x200;
pub const WEvMouseDown: l_ulong = 0x400;
pub const WEvMouseDClk: l_ulong = 0x800;
pub const WEvMouseR: l_ulong = 0x01;
pub const WEvMouseM: l_ulong = 0x02;
pub const WEvMouseL: l_ulong = 0x04;

pub const WEvMouseLeft: l_ulong = 0xFFFF1101;
pub const WEvMouseEnter: l_ulong = 0xFFFF1102;
pub const WEvMouseMove: l_ulong = 0xFFFF1103;
pub const WEvMouseEnterDelay: l_ulong = 0xFFFF1104;
pub const WEvMouseRUp: l_ulong = 0xFFFF1201;
pub const WEvMouseMUp: l_ulong = 0xFFFF1202;
pub const WEvMouseLUp: l_ulong = 0xFFFF1204;
pub const WEvMouseRDown: l_ulong = 0xFFFF1401;
pub const WEvMouseMDown: l_ulong = 0xFFFF1402;
pub const WEvMouseLDown: l_ulong = 0xFFFF1404;
pub const WEvMouseRDClk: l_ulong = 0xFFFF1801;
pub const WEvMouseMDClk: l_ulong = 0xFFFF1802;
pub const WEvMouseLDClk: l_ulong = 0xFFFF1804;

pub const WEvMouseRClick: l_ulong = WEvMouseRUp;
pub const WEvMouseMClick: l_ulong = WEvMouseMUp;
pub const WEvMouseLClick: l_ulong = WEvMouseLUp;

pub const WEvNotifyLostFocus: l_ulong = 0xFFFF4001;
pub const WEvNotifyFocused: l_ulong = 0xFFFF4002;
pub const WEvNotifySameFocus: l_ulong = 0xFFFF4003;
pub const WEvNotifySelect: l_ulong = 0xFFFF4004;
pub const WEvNotifyUnSelect: l_ulong = 0xFFFF4005;
pub const MSG_NOTIFY_AUTO_RESIZE: l_ulong = 0xFFFF4006;
pub const MSG_DRAGCANCEL: l_ulong = 0xFFFF4010;

pub const MSG_OK: l_int = 0xFFFF8001;
pub const MSG_CANCEL: l_int = 0xFFFF8002;
pub const MSG_YES: l_int = 0xFFFF8004;
pub const MSG_NO: l_int = 0xFFFF8008;
pub const MSG_APPLY: l_int = 0xFFFF8016;
pub const MSG_YESALL: l_int = 0xFFFF8017;

pub const WCF_SATELLITE: l_ulong = 0x0001;
pub const WCF_BOOK: l_ulong = 0x0002;
pub const WCF_PAGE: l_ulong = 0x0004;
pub const WCF_CONTAINER: l_ulong = 0x0008;

pub const SP_VERTICAL: l_byte = 1;
pub const SP_HORIZONTAL: l_byte = 2;
