// Rust translation of include/timer.h (oZone GUI, trunk r248)
pub type l_ubig = u64;
pub type l_bool = i32;
pub type PApplication = *mut ();
pub type PTimer = *mut TTimer;

pub struct TTimer {
    pub App: PApplication,
    pub LastCall: l_ubig,
    pub Period: l_ubig,
    pub Enable: l_bool,
    pub Args: *mut (),
    pub Poll: Option<fn(*mut ())>,
}

pub fn TIMER(o: *mut TTimer) -> *mut TTimer { o }
pub fn NewTimer(App: PApplication, Period: l_ubig, Poll: Option<fn(*mut ())>, Args: *mut ()) -> PTimer { todo!() }
pub fn KillTimer(o: PTimer) {}
pub fn TimerSetPeriod(o: PTimer, Period: l_ubig) {}
pub fn ThreadTimerWait(Period: l_ubig) {}
pub fn TimersPoll() {}
pub fn InitTimer() {}
pub fn ShutDownTimer() {}
pub static mut ATime: l_ubig = todo!();
