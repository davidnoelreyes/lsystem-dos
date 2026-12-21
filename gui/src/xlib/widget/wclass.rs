// Rust translation of src/xlib/widget/wclass.c (oZone GUI, trunk r248)
pub type l_long = i32;
pub type l_int = i32;
pub type l_bool = i32;
pub type l_ulong = u32;
pub type l_text = *const u8;
pub type l_ptr = *mut ();
pub type PWidgetClass = *mut TWidgetClass;
pub type PPropType = *mut TPropType;
pub type PWidgetProp = *mut TWidgetProp;
pub type PWidgetPropFlag = *mut TWidgetPropFlag;
pub type PList = *mut ();
pub type PFile = *mut ();

pub static mut WidgetClasses: PList = todo!();
pub static mut PropTypes: PList = todo!();

pub fn FreeWidgetClass(o: PWidgetClass) {}
pub fn CreateWidgetClass(Id: l_ulong, Parent: PWidgetClass, Flags: l_ulong) -> PWidgetClass { todo!() }
pub fn GetWidgetClass(Id: l_ulong) -> PWidgetClass { todo!() }
pub fn WidgetIsClassId(o: PWidget, Id: l_ulong) -> l_bool { false }
pub fn CreatePropType(Id: l_ulong, Duplicate: Option<fn(l_ptr) -> l_ptr>, Free: Option<fn(l_ptr)>, Write: Option<fn(PFile, l_ptr)>, Read: Option<fn(PFile) -> l_ptr>) -> PPropType { todo!() }
pub fn GetPropType(Id: l_ulong) -> PPropType { todo!() }
pub fn WriteInt(f: PFile, o: l_ptr) {}
pub fn WriteBool(f: PFile, o: l_ptr) {}
pub fn ReadInt(f: PFile) -> l_ptr { todo!() }
pub fn ReadBool(f: PFile) -> l_ptr { todo!() }
pub fn DuplicateInt(o: l_ptr) -> l_ptr { todo!() }
pub fn DuplicateBool(o: l_ptr) -> l_ptr { todo!() }
pub fn FreeWidgetProp(o: PWidgetProp) {}
pub fn FreeWidgetPropFlag(o: PWidgetPropFlag) {}
pub fn WClassRegisterPropEx(c: PWidgetClass, tid: l_ulong, name: l_text, Extra: l_ptr, FreeExtra: Option<fn(l_ptr)>) {}
pub fn WClassRegisterProp(c: PWidgetClass, tid: l_ulong, name: l_text) {}
pub fn WClassGetProp(c: PWidgetClass, name: l_text) -> PWidgetProp { todo!() }
pub fn WClassResgisterFlag(c: PWidgetClass, Property: l_text, Value: l_ulong, Name: l_text, Description: l_text) {}
pub fn WClassInstall() {}
pub fn WClassUnInstall() {}
