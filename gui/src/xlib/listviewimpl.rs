// Rust translation of src/xlib/listview.c (oZone GUI, trunk r248) -- esquema.
// El archivo completo (ListviewDrawItems, ListviewCalculateMax,
// ListviewGetItemUnderPoint, selección, columnas, drag&drop) se traducirá
// en un tramo aparte; aquí van las firmas declaradas.
pub type l_long = i32;
pub type l_int = i32;
pub type l_char = i8;
pub type l_ulong = u32;
pub type l_bool = i32;
pub type l_text = *const u8;
pub type p_bitmap = *mut ();
pub type PWidget = *mut TWidget;
pub type PList = *mut ();
pub type PListview = *mut TListview;
pub type PListviewItem = *mut TListviewItem;
pub type PListviewCol = *mut TListviewCol;
pub struct TPoint_ { pub x: l_int, pub y: l_int }
