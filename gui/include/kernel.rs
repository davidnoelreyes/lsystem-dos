// Rust translation of include/kernel.h (oZone GUI, trunk r248)

pub extern "C" {
    pub static mut KernelName: *const u8;
    pub static mut KernelCopyright: *const u8;
    pub static KernelVersion: i32;
    pub static mut KernelTextVersion: *const u8;
}
pub struct TApplication;
pub extern "C" {
    pub static mut SystemApp: TApplication;
}
#[inline]
pub fn SysPoll() {
    PollEvents();
    TimersPoll();
    PollTasks();
}
// The C header also pulls in (for types): list, error, dynld, debug, metrics,
// vfile, image, events, keyboard, mouse, tasks, registry, ini, grfx, screen,
// skin, text, utext, dms2, thread, timer, gfx, font headers.
// Their Rust translations live next to them (list.rs, error.rs, ...).
