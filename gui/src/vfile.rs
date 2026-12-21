// Rust translation of src/vfile.c (oZone GUI, trunk r248)
pub type l_long = i32;
pub type l_int = i32;
pub type l_short = i16;
pub type l_char = i8;
pub type l_ulong = u32;
pub type l_uchar = u8;
pub type l_bool = i32;
pub type l_text = *const u8;
pub type PFile = *mut ();
pub type PFileInfo = *mut ();
pub type PDrive = *mut ();
pub type PFileDriver = *mut ();
pub type PList = *mut ();
pub type FILE = *mut ();

pub fn filelength(name: l_text) -> l_long { 0 }
pub fn FreeFileDriver(o: PFileDriver) {}
pub fn file_read_char(f: PFile, o: l_char) -> l_bool { false }
pub fn file_read_short(f: PFile, o: l_short) -> l_bool { false }
pub fn file_read_long(f: PFile, o: l_long) -> l_bool { false }
pub fn file_write_char(f: PFile, o: l_char) -> l_bool { false }
pub fn file_write_short(f: PFile, o: l_short) -> l_bool { false }
pub fn file_write_long(f: PFile, o: l_long) -> l_bool { false }
pub fn file_get_char(f: PFile) -> l_int { 0 }
pub fn ReadString(f: FILE) -> l_text { todo!() }
pub fn WriteString(f: FILE, s: l_text) -> l_bool { false }
pub fn file_get_mlong(f: PFile) -> l_long { 0 }
pub fn FileNameToPath(Dir: l_text, File: l_text) -> l_text { todo!() }
pub fn RemoveDrive(o: PDrive) {}
pub fn AddDrive(Name: l_text, Type: l_uchar, Ex1: *mut (), Ex2: *mut (), Driver: PFileDriver) -> PDrive { todo!() }
pub fn FreeFileInfo(o: PFileInfo) {}
pub fn FreeDrive(o: PDrive) {}
pub fn FoundDrive(File: l_text, Out: l_text) -> PDrive { todo!() }
pub fn ListDir(Dir: l_text, Attrib: l_uchar) -> PList { todo!() }
pub fn ListDir2(fi: PFileInfo, Attrib: l_uchar) -> PList { todo!() }
pub fn InitLinuxFileDriver() {}
pub fn InitMsDosFileDriver() {}
pub fn InitRootFileDriver() {}
pub fn DebugListDir(Dir: l_text) {}
pub fn FileRename(File: l_text, NewName: l_text) -> l_bool { false }
pub fn DirRename(File: l_text, NewName: l_text) -> l_bool { false }
pub fn FileOpen(File: l_text, Mode: l_text) -> PFile { todo!() }
pub fn FileOpen2(fi: PFileInfo, Mode: l_text) -> PFile { todo!() }
pub fn FileClose(f: PFile) {}
pub fn FileEOF(f: PFile) -> l_int { 0 }
pub fn FileRead(o: *mut (), n: l_ulong, s: l_ulong, f: PFile) -> l_int { 0 }
pub fn FileWrite(o: *mut (), n: l_ulong, s: l_ulong, f: PFile) -> l_int { 0 }
pub fn FileSetPos(f: PFile, Pos: l_ulong) -> l_int { 0 }
pub fn FileSeek(f: PFile, Pos: l_long, Type: l_int) -> l_int { 0 }
pub fn FileGetPos(f: PFile, Pos: l_ulong) -> l_int { 0 }
pub fn FileLength(f: PFile) -> l_ulong { 0 }
pub fn FileGets(s: l_text, n: l_int, f: PFile) -> l_text { todo!() }
pub fn FileWriteBinString(f: PFile, Txt: l_text) -> l_bool { false }
pub fn FileReadBinString(f: PFile) -> l_text { todo!() }
pub fn FileWriteTextString(f: PFile, Txt: l_text) -> l_bool { false }
pub fn FilePrintf(f: PFile, Format: l_text, ...) -> l_bool { false }
pub fn FileGetInfo(File: l_text) -> PFileInfo { todo!() }
pub fn FileSetAttributes(File: l_text, Attrib: l_uchar) -> l_bool { false }
pub fn GetPathParent(dir: l_text) -> l_text { todo!() }
