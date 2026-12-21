pub type l_ulong = u32;
pub type l_text = *const u8;
pub type l_int = i32;
pub type l_bool = i32;
pub type p_bitmap = *mut ();
pub type PWidget = *mut TWidget;
pub type PEvent = *mut ();

pub const AppVersion: l_ulong = ULONG_ID(0, 1, 0, 0);
pub static AppName: [l_char; 6] = *b"conlib";
pub static nUID: [u8; 13] = *b"conlib";
pub static NeededLibs: [*const l_text; 1] = [b"\0" as *const l_text];

pub static mut ConsoleClass: PWidgetClass = todo!();

pub struct TWidget;
pub struct TConsole { pub Color: l_int, pub flags: l_int, pub cursor: l_int }

pub type PWidgetClass = *mut TWidgetClass;

pub fn AppEventHandler(o: PWidget, Ev: PEvent) -> l_bool { false }
pub fn TimerPoll(arg: *mut ()) {}
pub fn TimerPoll1(arg: *mut ()) {}
pub fn ConsoleDraw(o: PWidget, buffer: p_bitmap, w: PRect) {}
pub fn ConsoleEventHandler(o: PWidget, Ev: PEvent) -> l_bool { false }
pub fn ClearConsole(Cons: PConsole) {}
pub fn SetPos(Cons: PConsole, x: l_long, y: l_long) {}
pub fn CursorMoveRight(o: PConsole) {}
pub fn CursorMoveLeft(o: PConsole) {}
pub fn PutChar(o: PConsole, c: l_char) {}
pub fn NewConsole(App: PApplication) -> PConsole { todo!() }
pub fn ConsoleStdOutFileWrite(f: PFile, d: *mut (), s: l_ulong) -> l_int { 0 }
pub fn GetKey(App: PApplication) -> l_int { 0 }
pub fn ConsoleStdInFileRead(f: PFile, d: *mut (), s: l_ulong) -> l_int { 0 }
pub fn Printf(App: PApplication, Format: l_text, ...) {}
pub fn Prompt(App: PApplication) -> l_text { todo!() }
pub fn _CloseConsole(Cons: PConsole) {}
pub fn CloseConsole(App: PApplication) {}
pub fn _ExternConsolePreInit(App: PApplication) {}
pub fn _ExternConsolePreUnInit(App: PApplication) {}
pub fn LibMain(argc: l_int, argv: l_text) -> l_int { 0 }
pub fn Close() {}
