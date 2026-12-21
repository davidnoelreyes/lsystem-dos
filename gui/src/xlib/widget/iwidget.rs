// Rust translation of src/xlib/widget/iwidget.c (oZone GUI, trunk r248)
pub type l_long = i32;
pub type l_int = i32;
pub type l_ulong = u32;
pub type l_text = *const u8;
pub type l_bool = i32;
pub type l_ptr = *mut ();
pub type PWidgetClass = *mut TWidgetClass;
pub type PWidget = *mut TWidget;
pub type PApplication = *mut ();
pub type PFile = *mut ();
pub type PErrorHandler = *mut ();

pub struct TWidget;
pub static mut WidgetClasses: PList = todo!();
pub static mut PropTypes: PList = todo!();

pub fn NewiWidget(C: PWidgetClass) -> *mut () { todo!() }
pub fn InsertiWidgetBefore(o: *mut (), i: *mut (), b: *mut ()) {}
pub fn ComplieiWidget(App: PApplication, iw: *mut ()) -> PWidget { todo!() }
pub fn FreeiWidget(o: PWidget) {}
pub fn WritePropertiesList(f: PFile, vl: PList, wcl: PWidgetClass) {}
pub fn iWidgetSave(file: PFile, Data: l_ptr, EndOffset: *mut l_ulong, ExtraSave: *mut l_ulong, h: PErrorHandler) -> l_bool { false }
pub fn LoadPropertiesList(f: PFile, vl: PList, wcl: PWidgetClass) {}
pub fn iWidgetLoad(file: PFile, Data: l_ptr, EndOffset: *mut l_ulong, ExtraLoad: *mut l_ulong, h: PErrorHandler) -> l_bool { false }
pub fn WidgetSetRProp(o: PWidget, Name: l_text, Value: l_ptr, Redraw: l_bool) -> l_bool { false }
pub fn WidgetGetRProp(o: PWidget, Name: l_text) -> l_ptr { todo!() }
pub fn iWidgetInstall() {}
pub fn iWidgetUnInstall() {}