// Rust translation of include/vfile.h (oZone GUI, trunk r248)
pub type l_text = *const u8;
pub type l_long = i32;
pub type l_short = i16;
pub type l_int = i32;
pub type l_ulong = u32;
pub type l_uchar = u8;
pub type l_bool = i32;
pub type l_ptr = *mut ();
pub type PFile = *mut ();
pub type PFileInfo = *mut ();
pub type PDrive = *mut ();
pub type PFileDriver = *mut ();
pub type PList = *mut ();
pub type FILE = *mut ();

pub struct TFileInfo {
    pub Name: l_text,
    pub VPathName: l_text,
    pub LocalName: l_text,
    pub Attributes: l_uchar,
    pub Type: l_uchar,
    pub MTime: l_ulong,
    pub ATime: l_ulong,
    pub CTime: l_ulong,
    pub Size: l_ulong,
    pub Drive: PDrive,
    pub FMS: *mut (),
    pub Ex: *mut (),
}
pub type PFileRef = *mut TFileRef;
pub struct TFileRef {
    pub SName: l_text,
    pub LocalName: l_text,
    pub Attributes: l_uchar,
    pub Size: l_ulong,
    pub Drive: PDrive,
}
pub struct TFile {
    pub Drive: PDrive,
    pub Ex1: *mut (),
    pub Ex2: *mut (),
    pub FileSize: l_ulong,
    pub BufferSize: l_ulong,
    pub BufferPos: l_ulong,
    pub Pos: l_ulong,
    pub Buffer: *mut l_uchar,
    pub Flags: l_ulong,
}
pub struct TDrive {
    pub Name: l_text,
    pub TotalSpace: l_ulong,
    pub UsedSpace: l_ulong,
    pub Type: l_uchar,
    pub Ex1: *mut (),
    pub Ex2: *mut (),
    pub Driver: PFileDriver,
}
pub struct TFileDriver {
    pub DriverName: l_text,
    pub FileOpen: Option<fn(PDrive, l_text, l_text) -> PFile>,
    pub FileClose: Option<fn(PFile)>,
    pub FileRead: Option<fn(PFile, *mut (), l_ulong) -> l_int>,
    pub FileWrite: Option<fn(PFile, *mut (), l_ulong) -> l_int>,
    pub FileGetPos: Option<fn(PFile, l_ulong) -> l_int>,
    pub FileSeek: Option<fn(PFile, l_int, l_long) -> l_int>,
    pub FileEOF: Option<fn(PFile) -> l_int>,
    pub FileDelete: Option<fn(PDrive, l_text) -> l_bool>,
    pub FileRename: Option<fn(PDrive, l_text, l_text) -> l_bool>,
    pub FileGetInfo: Option<fn(PDrive, l_text, l_text) -> PFileInfo>,
    pub FileFlush: Option<fn(PFile) -> l_int>,
    pub DirMake: Option<fn(PDrive, l_text) -> l_bool>,
    pub DirDelete: Option<fn(PDrive, l_text) -> l_bool>,
    pub DirRename: Option<fn(PDrive, l_text, l_text) -> l_bool>,
    pub List: Option<fn(PDrive, l_text, l_text, l_uchar) -> PList>,
    pub RefreshDriveInfo: Option<fn(PDrive)>,
    pub FileSetAttributes: Option<fn(PDrive, l_text, l_uchar) -> l_bool>,
}

pub const FA_RDONLY: l_uchar = 1;
pub const FA_HIDDEN: l_uchar = 2;
pub const FA_SYSTEM: l_uchar = 4;
pub const FA_LABEL: l_uchar = 8;
pub const FA_DIREC: l_uchar = 16;
pub const FA_ARCH: l_uchar = 32;

pub fn file_read_char(f: PFile, o: l_char) -> l_bool { false }
pub fn file_read_short(f: PFile, o: l_short) -> l_bool { false }
pub fn file_read_long(f: PFile, o: l_long) -> l_bool { false }
pub fn file_write_char(f: PFile, o: l_char) -> l_bool { false }
pub fn file_write_short(f: PFile, o: l_short) -> l_bool { false }
pub fn file_write_long(f: PFile, o: l_long) -> l_bool { false }
pub fn file_get_char(f: PFile) -> l_int { 0 }
pub fn file_get_mlong(f: PFile) -> l_long { 0 }
pub fn WriteString(f: FILE, s: l_text) -> l_bool { false }
pub fn ReadString(f: FILE) -> l_text { todo!() }
pub fn GSVFSResolvePath(szPath: l_text) -> l_text { todo!() }
pub fn GSFileOpen(szPath: l_text, szMode: l_text) -> FILE { todo!() }
pub fn GSFileClose(f: FILE) {}
pub fn GSSystemVFSInstall() -> l_int { 0 }

pub fn FreeDrive(o: PDrive) {}
pub fn FreeFileInfo(o: PFileInfo) {}
pub const FSF_READ: l_uchar = 0x01;
pub const FSF_WRITE: l_uchar = 0x02;
pub fn ListDir(Dir: l_text, Attrib: l_uchar) -> PList { todo!() }
pub fn FileOpen(File: l_text, Mode: l_text) -> PFile { todo!() }
pub fn FileOpen2(fi: PFileInfo, Mode: l_text) -> PFile { todo!() }
pub fn FileClose(f: PFile) {}
pub fn FileRead(o: *mut (), n: l_ulong, s: l_ulong, f: PFile) -> l_int { 0 }
pub fn FileWrite(o: *mut (), n: l_ulong, s: l_ulong, f: PFile) -> l_int { 0 }
pub fn FileSetPos(f: PFile, Pos: l_ulong) -> l_int { 0 }
pub fn FileSeek(f: PFile, Pos: l_long, Type: l_int) -> l_int { 0 }
pub fn FileGetPos(f: PFile, Pos: l_ulong) -> l_int { 0 }
pub fn FileLength(f: PFile) -> l_ulong { 0 }
pub fn FileWriteBinString(f: PFile, Txt: l_text) -> l_bool { false }
pub fn FileReadBinString(f: PFile) -> l_text { todo!() }
pub fn FileWriteTextString(f: PFile, Txt: l_text) -> l_bool { false }
pub fn FilePrintf(f: PFile, Format: l_text, ...) -> l_bool { false }
pub fn FileNameToPath(Dir: l_text, File: l_text) -> l_text { todo!() }
pub fn GetPathParent(dir: l_text) -> l_text { todo!() }
pub fn FileGetInfo(File: l_text) -> PFileInfo { todo!() }
pub fn FileSetAttributes(File: l_text, Attrib: l_uchar) -> l_bool { false }
pub fn AddFileInfoToList(Lst: PList, Name: l_text, VDir: l_text, Attributes: l_uchar, Type: l_uchar, MTime: l_ulong, ATime: l_ulong, CTime: l_ulong, Size: l_ulong, Drive: PDrive, FMS: *mut (), Ex: *mut ()) -> PFileInfo { todo!() }
pub fn AddDrive(Name: l_text, Type: l_uchar, Ex1: *mut (), Ex2: *mut (), Driver: PFileDriver) -> PDrive { todo!() }
pub fn FreeFileRef(o: PFileRef) {}
pub fn NewFileReference(f: PFileInfo, SName: l_text) -> PFileRef { todo!() }
pub fn _GenerateFileRefs(Lst: PList, f: PFileInfo, SDir: l_text, CallBack: Option<fn(*mut (), l_text)>, id: *mut ()) -> l_bool { false }
pub fn ListDir2(fi: PFileInfo, Attrib: l_uchar) -> PList { todo!() }
pub fn _GenerateFileRefs2(Lst: PList, f: PFileRef, SDir: l_text, CallBack: Option<fn(*mut (), l_text)>, id: *mut ()) -> l_bool { false }
pub fn MakeDir(Path: l_text) -> l_bool { false }
pub fn FileEOF(f: PFile) -> l_int { 0 }
pub fn FileVPathName(D: PDrive, LocalName: l_text) -> l_text { todo!() }
pub fn FileRename(File: l_text, NewName: l_text) -> l_bool { false }
pub fn DirRename(File: l_text, NewName: l_text) -> l_bool { false }
pub fn FileGets(s: l_text, n: l_int, f: PFile) -> l_text { todo!() }
pub fn ResolveFileName(File: l_text) -> l_text { todo!() }
pub fn RelativeName(Dir: l_text, AbsFile: l_text) -> l_text { todo!() }
pub fn RemoveDrive(o: PDrive) {}
pub fn GSSystemVFSUnInstall() {}
