// Rust translation of include/dynld.h (oZone GUI, trunk r248)
pub type l_long = i64;
pub type l_int = i32;
pub type l_ulong = u32;
pub type l_uchar = u8;
pub type l_text = *const u8;
pub type l_uid = [u8; 13];

pub type PConsole = *mut ();
pub type PApplication = *mut ();
pub type PList = *mut ();
pub type PFile = *mut ();
pub type PErrorHandler = *mut ();
pub type PIcon = *mut ();
pub type PDynLdHeader = *mut TDynLdHeader;
pub type PDynLdReloc = *mut TDynLdReloc;
pub type PDynLdExt = *mut TDynLdExt;
pub type PSymbol = *mut TSymbol;
pub type PDynLdEvent = *mut ();

pub struct TApplication {
    pub Name: l_text,
    pub FileName: l_text,
    pub Version: l_ulong,
    pub Data: *mut (),
    pub Main: Option<fn(l_int, l_text) -> l_int>,
    pub Close: Option<fn()>,
    pub Ressource: PList,
    pub State: l_uchar,
    pub Type: l_char,
    pub ThreadId: l_int,
    pub UID: l_uid,
    pub Libs: *mut l_uid,
    pub Users: l_ulong,
    pub Cons: PConsole,
    pub StdIn: PFile,
    pub StdOut: PFile,
    pub Icon: *mut (),
    pub argc: l_int,
    pub argv: *mut l_text,
    pub Host: PApplication,
}
pub struct TDynLdHeader {
    pub Magic: l_ulong,
    pub FileFormatVersion: l_ulong,
    pub SupportedApiVersion: l_ulong,
    pub Time: l_ulong,
    pub Relocations: l_ulong,
    pub Importations: l_ulong,
    pub Size: l_ulong,
    pub UID: l_uid,
    pub FileVersion: l_ulong,
    pub Flags: l_ulong,
    pub Type: l_uchar,
    pub MainOffset: l_ulong,
    pub CloseOffset: l_ulong,
    pub LibsOffset: l_ulong,
    pub Compression: l_uchar,
    pub OriginalSize: l_ulong,
    pub RessourceOffset: l_ulong,
    pub RessourceEntries: l_ulong,
}
pub struct TDynLdReloc { pub Type: l_ulong, pub Address: l_ulong, pub Symbol: l_ulong }
pub struct TDynLdExt { pub Name: l_text, pub Symbol: l_ulong }
pub struct TSymbol { pub Itm: TListItem_, pub App: PApplication }
pub struct TListItem_ { pub Next: *mut (), pub Prev: *mut () }

pub fn InitDynLd() {}
pub fn ShutDownDynLd() {}
pub fn DynLdRun(Filename: l_text, Args: l_text) -> PApplication { todo!() }
pub fn DynLdRun2(Filename: l_text, Args: l_text) -> PApplication { todo!() }
pub fn DynLdRunEx(Filename: l_text, argc: l_int, argv: l_text, Host: PApplication, h: PErrorHandler) -> PApplication { todo!() }
pub fn CloseApp(App: PApplication) {}
pub fn AddSymbol(Name: l_text, Value: *mut (), App: PApplication) -> PSymbol { todo!() }
pub fn ResolveSymbol(App: PApplication, Name: l_text) -> l_long { 0 }
pub fn DynLdInstallLibrary(file: l_text) -> l_bool { false }
pub fn _ParseArgs(Args: l_text, Initial: l_text, argc: *mut l_int, argv: *mut *mut l_text) {}
pub fn DuplicateArgs(argc: l_int, argv: l_text) -> *mut l_text { todo!() }
pub fn FreeArgs(argc: l_int, argv: l_text) {}
pub fn RegistryLoadLibraries(Name: l_text) {}
pub fn InstallAppExtender(Init: Option<fn(PApplication)>, DeInit: Option<fn(PApplication)>) -> PAppExtender { todo!() }
pub fn RemoveAppExtender(o: PAppExtender) {}
