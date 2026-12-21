// Rust translation of src/thread.c (oZone GUI, trunk r248)
pub type l_ulong = u32;
pub type l_int = i32;
pub type l_long = i32;
pub type l_text = *const u8;
pub type l_bool = i32;
pub type PApplication = *mut ();
pub type PThread = *mut ();
pub fn ThreadStart(App: PApplication, StackSize: l_int) -> PThread { todo!() }
pub fn ThreadKill(tid: l_int) {}
pub fn ThreadKillByName(Name: l_text) {}
pub fn ThreadIsRunning(tid: l_int) -> l_bool { false }
pub fn ThreadGetName(tid: l_int) -> l_text { todo!() }
