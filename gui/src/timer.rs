// Rust translation of src/timer.c (oZone GUI, trunk r248)
pub type l_long = i32;
pub type l_int = i32;
pub type l_ubig = u64;
pub type l_bool = i32;
pub type l_text = *const u8;
pub type PApplication = *mut ();
pub type PTimer = *mut TTimer;

pub fn AClock() {}
pub fn TimersPoll() {}
pub fn ThreadTimerWait(Period: l_ubig) {}
pub fn TimerSetPeriod(o: PTimer, Period: l_ubig) {}
pub fn NewTimer(App: PApplication, Period: l_ubig, Poll: Option<fn(*mut ())>, Args: *mut ()) -> PTimer { todo!() }
pub fn KillTimer(o: PTimer) {}
pub fn InitTimer() {}
pub fn ShutDownTimer() {}
pub struct TTimer { pub App: PApplication, pub LastCall: l_ubig, pub Period: l_ubig, pub Enable: l_bool, pub Args: *mut (), pub Poll: Option<fn(*mut ())> }
