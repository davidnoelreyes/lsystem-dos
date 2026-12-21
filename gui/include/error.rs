// Rust translation of include/error.h (oZone GUI, trunk r248)

pub const ERROR_NOTENOUGHMEMORY: l_int = 0xFF0FF001;
pub const ERROR_ENABLETOSTARTLWP: l_int = 0xFF0FF002;
pub const ERROR_FILENOTFOUND: l_int = 0xFF0FF003;
pub const ERROR_UNABLETOREAD: l_int = 0xFF0FF004;
pub const ERROR_UNABLETOWRITE: l_int = 0xFF0FF005;
pub const ERROR_INVALIDFILE: l_int = 0xFF0FF006;
pub const ERROR_CANTOPENTOWRITE: l_int = 0xFF0FF007;

pub fn ExceptionHandlerInstall() {}
pub fn ExceptionHandlerUninstall() {}

pub struct TError {
    pub l: TBListItem,
    pub ErrorCode: l_int,
    pub Description: l_text,
    pub Log: l_text,
}
pub type PError = *mut TError;
pub const ERROR: fn(o: *mut TError) -> *mut TError = |o| o;

pub struct TErrorHandler {
    pub TBList: TBList,
}
pub type PErrorHandler = *mut TErrorHandler;

pub fn CreateError(h: PErrorHandler, ErrorCode: l_int, Description: l_text) {}
pub fn ErrorLogEx(h: PErrorHandler, txt: l_text) {}
pub fn ErrorLog(h: PErrorHandler, txt: l_text, ...) {}
pub fn CreateErrorHandler() -> PErrorHandler { todo!() }
pub fn FreeErrorHandler(h: PErrorHandler) {}
pub const EHandlerIsError: fn(h: PErrorHandler) -> bool = |h| true;
