// Rust translation of include/events.h (oZone GUI, trunk r248)
pub type l_int = i32;
pub type l_ulong = u32;
pub type l_text = *const u8;
pub type l_bool = i32;
pub type PPoint = *mut TPoint;
pub type PEvent = *mut TEvent;

pub struct TPoint { pub x: l_int, pub y: l_int }
pub struct TMouseState {
    pub p: TPoint,
    pub z: l_int,
    pub b: l_ulong,
}
pub struct TKeybState {
    pub Key: l_int,
    pub Shift: l_int,
}
pub struct TEvent {
    pub Type: l_int,
    pub Message: l_ulong,
    pub Extra: *mut (),
    pub Keyb: TKeybState,
    pub Mouse: TMouseState,
}
pub type TMouseStatePtr = *mut TMouseState;
pub type TKeybStatePtr = *mut TKeybState;
pub type PEventGenerators = *mut TEventGenerators;
pub struct TEventGenerators {
    pub Generator: Option<fn(PEvent)>,
    pub Enabled: l_bool,
    pub Next: PEventGenerators,
}
pub type PEventHandlers = *mut TEventHandlers;
pub struct TEventHandlers {
    pub Handler: Option<fn(PEvent)>,
    pub Prev: PEventHandlers,
    pub Next: PEventHandlers,
}

pub const EV_NOTHING: l_int = 0x00000000;
pub const EV_MESSAGE: l_int = 0x00000001;
pub const EV_KEYBOARD: l_int = 0x00000002;
pub const EV_MOUSE: l_int = 0x00000004;
pub const MSG_NOTHING: l_int = 0;
pub const MSG_QUIT: l_int = 1;
pub const MSG_KILLAPP: l_int = 2;
pub const MSG_COPY: l_ulong = 0xFFFF5000;
pub const MSG_PASTE: l_ulong = 0xFFFF5001;
pub const MSG_CUT: l_ulong = 0xFFFF5002;
pub const MSG_DELETE: l_ulong = 0xFFFF5003;

pub fn InstallEventGenerator(Generator: Option<fn(PEvent)>) {}
pub fn InstallEventHandler(Handler: Option<fn(PEvent)>) {}
pub fn RemoveEventHandler(Handler: Option<fn(PEvent)>) {}
pub fn GenerateEvent(Event: PEvent) {}
pub fn HandleEvent(Event: PEvent) {}
pub fn EventsThread(arg: *mut ()) {}
pub fn PollEvents() {}
pub fn InitializeEventsSystem() {}
pub fn ShutdownEventsSystem() {}
pub fn EventAssign(Ev: *mut TEvent, Type: l_int, Message: l_ulong, Extra: *mut (), Keyb: TKeybState, Mouse: TMouseState) {}
pub fn NewEvent(Type: l_int, Message: l_ulong, Extra: *mut (), Keyb: TKeybState, Mouse: TMouseState) -> PEvent { todo!() }

pub static mut EventHandlers: PEventHandlers = todo!();
pub static mut EventGenerators: PEventGenerators = todo!();
