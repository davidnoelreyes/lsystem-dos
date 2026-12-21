// Rust translation of include/sound.h (oZone GUI, trunk r248)
pub type l_ulong = u32;
pub type l_int = i32;
pub type l_bool = i32;
pub type PSStream = *mut TSStream;
pub type PSStreamDriver = *mut TSStreamDriver;
pub type PFile = *mut ();
pub type PFileInfo = *mut ();

pub struct TSStreamDriver {
    pub Codec: l_ulong,
    pub ExtractSample: Option<fn(PSStream, *mut ()) -> l_int>,
    pub SetPosMsec: Option<fn(PSStream, l_ulong) -> l_bool>,
    pub GetPosMsec: Option<fn(PSStream, l_ulong) -> l_bool>,
    pub GetLengthMsec: Option<fn(PSStream, l_ulong) -> l_bool>,
    pub Free: Option<fn(PSStream) -> l_bool>,
}
pub struct TSStream {
    pub Driver: PSStreamDriver,
    pub f: PFile,
    pub Ex: *mut (),
    pub Finished: l_bool,
    pub Playing: l_bool,
}
pub type TSAMPLE = *mut ();

pub fn SSTREAM(o: PSStream) -> PSStream { o }
pub fn NewSoundStream(Drv: PSStreamDriver, f: PFile, Ex: *mut (), len: l_int, bits: l_int, stereo: l_int, freq: l_int) -> PSStream { todo!() }
pub fn PlaySoundStream(o: PSStream) -> l_bool { false }
pub fn PauseSoundStream(o: PSStream) -> l_bool { false }
pub fn SStreamGetPosMsec(o: PSStream, msec: l_ulong) -> l_bool { false }
pub fn SStreamGetLengthMsec(o: PSStream, msec: l_ulong) -> l_bool { false }
pub fn SStreamSetPosMsec(o: PSStream, msec: l_ulong) -> l_bool { false }
pub fn SStreamFree(o: PSStream) -> l_bool { false }
pub fn SetVolumeMidi(Volume: l_int) {}
pub fn SetVolumeDigi(Volume: l_int) {}
pub static mut VolumeDigi: l_int = 0;
pub static mut VolumeMidi: l_int = 0;
