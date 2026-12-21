// Rust translation of include/tasks.h (oZone GUI, trunk r248)
pub type l_bool = i32;
pub type PTask = *mut TTask;

pub struct TTask {
    pub Enabled: l_bool,
    pub Task: Option<fn(PTask)>,
    pub Prev: PTask,
    pub Next: PTask,
}
pub fn ENABLE_TASK(t: &mut TTask) { t.Enabled = TRUE }
pub fn DISABLE_TASK(t: &mut TTask) { t.Enabled = FALSE }
pub fn InstallTask(Task: Option<fn(PTask)>) -> PTask { todo!() }
pub fn RemoveTask(Task: PTask) {}
pub fn RunTasks(arg: *mut ()) {}
pub fn PollTasks() {}
pub static mut TaskList: PTask = todo!();
