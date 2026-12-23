//! Despachador INT 21h en Rust puro (Hito 2).
//!
//! Inspirado en `kernel/inthndlr.c` de FDOS/kernel: un `match` sobre AH con
//! servicios de consola, ficheros FAT, directorios, fecha/hora, memoria MCB,
//! vectores y PSP. No hay `alloc`: todos los buffers son fijos.

use super::mcb::McbArena;
use super::psp::Psp;
use super::regs::{raw_int21, Regs};
use crate::console::Console;
use crate::drivers::ata::AtaDrive;
use crate::fs::fat::{
    DirEntry, FatError, FatFs, ATTR_ARCHIVE, ATTR_DIRECTORY, ATTR_VOLUME_ID, LFN_MAX,
};
use crate::fs::ntfs::Ntfs;
use core::cmp::min;
use core::fmt::Write as _;
use core::ptr::{addr_of_mut, read_volatile, write_volatile};

const MAX_HANDLES: usize = 20;
const CF: u64 = 1 << 0;
const ERR_FUNC: u16 = 0x01;
const ERR_FILE: u16 = 0x02;
const ERR_PATH: u16 = 0x03;
const ERR_ACCESS: u16 = 0x05;
const ERR_MEMORY: u16 = 0x08;
const ERR_BAD_HANDLE: u16 = 0x06;
const ERR_NO_MORE: u16 = 0x12;
const ERR_INVALID_DRIVE: u16 = 0x14;

type DosResult<T> = Result<T, u16>;

static mut CONSOLE: Option<Console> = None;
static mut FAT: Option<FatFs<alloc::boxed::Box<dyn crate::fs::BlockDevice>>> = None;
static mut STATE: Option<DosState> = None;
static mut NTFS: Option<Ntfs<AtaDrive>> = None;
static mut VERIFY_FLAG: bool = false;
static mut BREAK_FLAG: bool = false;
static mut GUI_OUT: [u8; 2048] = [0; 2048];
static mut GUI_OUT_N: usize = 0;
static mut GUI_CAPTURE: bool = false;

pub fn gui_capture_start() { unsafe { GUI_CAPTURE = true; GUI_OUT_N = 0; } }
pub fn gui_capture_take(out: &mut [u8; 2048]) -> usize { unsafe { let n = GUI_OUT_N; out[..n].copy_from_slice(&GUI_OUT[..n]); GUI_OUT_N=0; GUI_CAPTURE=false; n } }
fn gui_capture_push_byte(b: u8) { unsafe { if GUI_CAPTURE && GUI_OUT_N < GUI_OUT.len() { GUI_OUT[GUI_OUT_N]=b; GUI_OUT_N+=1; } } }
fn gui_capture_push_slice(buf: &[u8]) { for &b in buf { gui_capture_push_byte(b); } }

#[derive(Clone, Copy)]
struct Date {
    year: u16,
    month: u8,
    day: u8,
    weekday: u8,
}

#[derive(Clone, Copy)]
struct Clock {
    hour: u8,
    minute: u8,
    second: u8,
    hundredths: u8,
}

#[derive(Clone, Copy)]
struct FileHandle {
    entry: DirEntry,
    pos: u32,
    flags: u8,
}

#[derive(Clone, Copy)]
struct FindState {
    active: bool,
    dir: Option<u32>,
    pattern: [u8; 128],
    pattern_len: usize,
    attr_mask: u8,
    index: usize,
}

impl FindState {
    const fn new() -> Self {
        Self {
            active: false,
            dir: None,
            pattern: [0; 128],
            pattern_len: 0,
            attr_mask: 0,
            index: 0,
        }
    }
}

struct DosState {
    handles: [Option<FileHandle>; MAX_HANDLES],
    dta: usize,
    cwd: Option<u32>,
    cwd_parent: Option<u32>,
    cwd_name: [u8; 13],
    cwd_name_len: usize,
    find: FindState,
    date: Date,
    clock: Clock,
    vectors: [u64; 256],
    psp: Psp,
    psp_seg: u16,
    mcb: McbArena,
    exit_code: u8,
    switchar: u8,
    machine_name: [u8; 16],
    cwd_path: [u8; 64],
    cwd_path_len: usize,
}

impl DosState {
    fn new() -> Self {
        let mut mcb = McbArena::new();
        mcb.init();
        Self {
            handles: [None; MAX_HANDLES],
            dta: 0,
            cwd: None,
            cwd_parent: None,
            cwd_name: [0; 13],
            cwd_name_len: 0,
            find: FindState::new(),
            date: Date {
                year: 2026,
                month: 12,
                day: 17,
                weekday: 4, // jueves
            },
            clock: Clock {
                hour: 3,
                minute: 50,
                second: 0,
                hundredths: 0,
            },
            vectors: [0; 256],
            psp: Psp::new(),
            psp_seg: 0x1000,
            mcb,
            exit_code: 0,
            switchar: b'/',
            machine_name: *b"L-SYSTEM\0\0\0\0\0\0\0\0",
            cwd_path: [0; 64],
            cwd_path_len: 0,
        }
    }
}

struct Resolved {
    parent: Option<u32>,
    entry: Option<DirEntry>,
    name83: [u8; 11],
    component: [u8; 128],
    component_start: usize,
    component_len: usize,
}

impl Resolved {
    fn path_component(&self) -> &[u8] {
        &self.component[..self.component_len]
    }
}

/// Traslada la informacion de arranque del Hito 1 al subsistema DOS.

unsafe fn ntfs() -> &'static mut Ntfs<AtaDrive> {
    (*addr_of_mut!(NTFS)).as_mut().expect("NTFS no inicializada")
}

pub fn init_ntfs(fs: Ntfs<AtaDrive>) {
    unsafe { (*addr_of_mut!(NTFS)) = Some(fs); }
}

pub fn ntfs_available() -> bool {
    unsafe { (*addr_of_mut!(NTFS)).is_some() }
}

pub fn for_each_ntfs_root_entry<F: FnMut(&[u8], bool, u64)>(mut cb: F) -> Result<usize, ()> {
    unsafe {
        let Some(fs) = (*addr_of_mut!(NTFS)).as_mut() else { return Err(()); };
        fs.for_each_root_entry(|name, is_dir, id| cb(name, is_dir, id)).map_err(|_| ())
    }
}

pub fn read_ntfs_root_file(name: &[u8], out: &mut [u8]) -> Result<usize, ()> {
    unsafe {
        let Some(fs) = (*addr_of_mut!(NTFS)).as_mut() else { return Err(()); };
        // Buscar en raiz (MFT scan) el nombre pedido (case-insensitive ASCII).
        let mut mft = [0u8; 1024];
        let mut fname = [0u8; 64];
        fs.read_mft_record(0, &mut mft).map_err(|_| ())?;
        let mut data_size: u64 = 0;
        let attr_off = u16::from_le_bytes([mft[20], mft[21]]) as usize;
        let mut off = attr_off;
        while off + 16 <= mft.len() {
            let atype = u32::from_le_bytes(mft[off..off+4].try_into().unwrap());
            if atype == 0xFFFF_FFFF { break; }
            let len = u32::from_le_bytes(mft[off+4..off+8].try_into().unwrap()) as usize;
            if len == 0 || off+len > mft.len() { break; }
            let non_res = mft[off+8];
            if atype == 0x80 && non_res != 0 {
                data_size = u64::from_le_bytes(mft[off+48..off+56].try_into().unwrap());
                break;
            }
            off += len;
        }
        let rec_size = 1024usize;
        let max_records = core::cmp::min((data_size / rec_size as u64) as usize, 256);
        for rec_idx in 16..max_records {
            let mut rec = [0u8; 1024];
            if fs.read_mft_record(rec_idx as u64, &mut rec).is_err() { continue; }
            if &rec[0..4] != b"FILE" { continue; }
            let flags = u16::from_le_bytes([rec[22], rec[23]]);
            if flags & 0x01 == 0 { continue; } // no en uso
            let (nlen, _parent, is_dir) = match fs.file_name(&rec, &mut fname) { Ok(v)=>v, Err(_)=>continue };
            if is_dir { continue; }
            // comparar nombre (ASCII case-insensitive)
            if nlen != name.len() {
                // también aceptar sin mayúsculas/minúsculas simple
                let mut same = nlen == name.len();
                if same {
                    for i in 0..nlen { if to_upper_ascii(fname[i]) != to_upper_ascii(name[i]) { same=false; break; } }
                }
                if !same { continue; }
            } else {
                let mut same = true;
                for i in 0..nlen { if to_upper_ascii(fname[i]) != to_upper_ascii(name[i]) { same=false; break; } }
                if !same { continue; }
            }
            // leer $DATA
            let n = fs.read_attr_unnamed(&rec, 0x80, out).map_err(|_| ())?;
            return Ok(n);
        }
        Err(())
    }
}

fn to_upper_ascii(b: u8) -> u8 {
    if b >= b'a' && b <= b'z' { b - 32 } else { b }
}


pub fn set_rtc_datetime(year: u16, month: u8, day: u8, hour: u8, minute: u8, second: u8) {
    unsafe {
        let Some(s) = (*addr_of_mut!(STATE)).as_mut() else { return; };
        s.date.year = year;
        s.date.month = month;
        s.date.day = day;
        s.clock.hour = hour;
        s.clock.minute = minute;
        s.clock.second = second;
    }
}

pub fn init(con: Console, fat: FatFs<alloc::boxed::Box<dyn crate::fs::BlockDevice>>) {
    crate::arch::idt::init();
    unsafe {
        *addr_of_mut!(CONSOLE) = Some(con);
        *addr_of_mut!(FAT) = Some(fat);
        *addr_of_mut!(STATE) = Some(DosState::new());
    }
}

/// Extrae la consola del subsistema DOS (para pasar al compositor Hito 3).
pub fn take_console() -> Option<Console> {
    unsafe { (*addr_of_mut!(CONSOLE)).take() }
}

pub fn console_mut() -> Option<&'static mut Console> {
    unsafe { (*addr_of_mut!(CONSOLE)).as_mut() }
}

/// Itera el directorio raiz del volumen FAT montado (para UI Hito 3/4).
pub fn for_each_root_entry<F: FnMut(&DirEntry)>(mut cb: F) -> Result<usize, FatError> {
    unsafe { fat().for_each_root_entry(|e| cb(e)) }
}

/// Itera el directorio actual.
pub fn for_each_cwd_entry<F: FnMut(&DirEntry)>(mut cb: F) -> Result<usize, FatError> {
    let dir = unsafe { state().cwd };
    unsafe { fat().for_each_dir_entry(dir, |e| cb(e)) }
}

pub fn cwd_is_root() -> bool {
    unsafe { state().cwd.is_none() }
}

/// Cambia directorio actual por componente/nombre simple (o "..", o "\" para raiz).
pub fn chdir_simple(name: &[u8]) -> Result<(), u16> {
    // rutas con separadores: resolver componente a componente
    if name != b"\\" && name != b"/" && name.iter().any(|&c| c == b'\\' || c == b'/') {
        let mut i = 0usize;
        if name.first() == Some(&b'\\') || name.first() == Some(&b'/') { chdir_simple(b"\\")?; i = 1; }
        while i < name.len() {
            while i < name.len() && (name[i] == b'\\' || name[i] == b'/') { i += 1; }
            if i >= name.len() { break; }
            let st = i;
            while i < name.len() && name[i] != b'\\' && name[i] != b'/' { i += 1; }
            let mut comp = &name[st..i];
            if comp.len() >= 2 && comp[1] == b':' { comp = &comp[2..]; }
            if comp.is_empty() { continue; }
            chdir_simple(comp)?;
        }
        return Ok(());
    }
    if name.is_empty() || name == b"\\" || name == b"/" {
        let s = unsafe { state() };
        s.cwd = None;
        s.cwd_parent = None;
        s.cwd_name = [0; 13];
        s.cwd_name_len = 0;
        s.cwd_path_len = 0;
        return Ok(());
    }
    if name == b".." {
        let s = unsafe { state() };
        let cur = s.cwd;
        let parent = match cur {
            Some(c) => with_fat(|f| f.parent_of(c))?,
            None => None,
        };
        s.cwd = parent;
        s.cwd_parent = match parent {
            Some(c) => with_fat(|f| f.parent_of(c))?,
            None => None,
        };
        // nombre aproximado: al subir perdemos nombre; mostrar vacío si raiz, o "?" si subdir
        if parent.is_none() {
            s.cwd_name = [0; 13];
            s.cwd_name_len = 0;
            s.cwd_path_len = 0;
        } else {
            let mut l = s.cwd_path_len;
            while l > 0 && s.cwd_path[l - 1] != b'\\' { l -= 1; }
            if l > 0 { l -= 1; }
            s.cwd_path_len = l;
            s.cwd_name = [0; 13];
            s.cwd_name[..2].copy_from_slice(b"..");
            s.cwd_name_len = 2;
        }
        return Ok(());
    }
    let dir = unsafe { state().cwd };
    let entry = find_in_dir(unsafe { fat() }, dir, name).ok_or(ERR_FILE)?;
    if !entry.is_dir() { return Err(ERR_PATH); }
    let (ename, enlen) = entry.short_name();
    let parent = with_fat(|f| f.parent_of(entry.first_cluster))?;
    let s = unsafe { state() };
    s.cwd = Some(entry.first_cluster);
    s.cwd_parent = parent;
    s.cwd_name = [0; 13];
    let n = core::cmp::min(enlen, 12);
    s.cwd_name[..n].copy_from_slice(&ename[..n]);
    s.cwd_name_len = n;
    let pl = s.cwd_path_len;
    if pl + 1 + n < 64 {
        s.cwd_path[pl] = b'\\';
        s.cwd_path[pl + 1..pl + 1 + n].copy_from_slice(&ename[..n]);
        s.cwd_path_len = pl + 1 + n;
    }
    Ok(())
}

pub fn cwd_display(buf: &mut [u8]) -> usize {
    if buf.len() < 3 { return 0; }
    buf[0]=b'C'; buf[1]=b':'; buf[2]=b'\\';
    let n = unsafe { state().cwd_path_len };
    if n == 0 { return 3; }
    let m = core::cmp::min(n, buf.len().saturating_sub(3));
    unsafe { buf[3..3+m].copy_from_slice(&state().cwd_path[..m]); }
    3+m
}

/// Lee un fichero del directorio actual a buffer (para TYPE).
/// Lee un fichero por ruta (absoluta o relativa, con subdirectorios).
/// Comprueba si existe un fichero por ruta (sin leerlo entero).
pub fn file_exists(path: &[u8]) -> bool {
    let s = unsafe { state() };
    let mut sp = [0u8; 130];
    let n = core::cmp::min(path.len(), 128);
    sp[..n].copy_from_slice(&path[..n]);
    sp[n] = 0;
    match resolve_path(unsafe { fat() }, s, FLAT_PTR_FLAG | sp.as_ptr() as u64, 0, true) {
        Ok(r) => unsafe { find_in_dir(fat(), r.parent, &r.component[..r.component_len]) }.is_some(),
        Err(_) => false,
    }
}

pub fn read_file_path(path: &[u8], out: &mut [u8]) -> Result<usize, u16> {
    let s = unsafe { state() };
    let mut sp = [0u8; 130];
    let n = core::cmp::min(path.len(), 128);
    sp[..n].copy_from_slice(&path[..n]);
    sp[n] = 0;
    let r = resolve_path(unsafe { fat() }, s, FLAT_PTR_FLAG | sp.as_ptr() as u64, 0, true)?;
    let entry = unsafe { find_in_dir(fat(), r.parent, &r.component[..r.component_len]) }.ok_or(ERR_FILE)?;
    with_fat(|f| f.read_file(&entry, 0, out))
}

pub fn read_file_cwd(name: &[u8], out: &mut [u8]) -> Result<usize, u16> {
    let dir = unsafe { state().cwd };
    let entry = find_in_dir(unsafe { fat() }, dir, name).ok_or(ERR_FILE)?;
    if entry.is_dir() { return Err(ERR_ACCESS); }
    with_fat(|f| f.read_file(&entry, 0, out))
}

/// Lee un fichero del directorio actual desde un offset.
pub fn read_file_cwd_at(name: &[u8], offset: u32, out: &mut [u8]) -> Result<usize, u16> {
    let dir = unsafe { state().cwd };
    let entry = find_in_dir(unsafe { fat() }, dir, name).ok_or(ERR_FILE)?;
    if entry.is_dir() { return Err(ERR_ACCESS); }
    with_fat(|f| f.read_file(&entry, offset, out))
}

pub fn mkdir_cwd(name: &[u8]) -> Result<(), u16> {
    let dir = unsafe { state().cwd };
    if find_in_dir(unsafe { fat() }, dir, name).is_some() { return Err(ERR_ACCESS); }
    let name83 = to_name83(name);
    with_fat(|f| f.create_dir(dir, name83).map(|_| ()))
}

pub fn rmdir_cwd(name: &[u8]) -> Result<(), u16> {
    let dir = unsafe { state().cwd };
    let entry = find_in_dir(unsafe { fat() }, dir, name).ok_or(ERR_FILE)?;
    if !entry.is_dir() { return Err(ERR_PATH); }
    with_fat(|f| f.delete_entry(&entry))
}

pub fn del_cwd(name: &[u8]) -> Result<(), u16> {
    let dir = unsafe { state().cwd };
    let entry = find_in_dir(unsafe { fat() }, dir, name).ok_or(ERR_FILE)?;
    if entry.is_dir() { return Err(ERR_ACCESS); }
    with_fat(|f| f.delete_entry(&entry))
}

pub fn write_text_cwd(name: &[u8], data: &[u8]) -> Result<(), u16> {
    let dir = unsafe { state().cwd };
    let name83 = to_name83(name);
    let mut entry = with_fat(|f| f.create_file(dir, name83, ATTR_ARCHIVE))?;
    // truncar ya lo hace create_file; escribir desde 0
    with_fat(|f| f.write_file(&mut entry, 0, data).map(|_| ()))
}

pub fn rename_cwd(old: &[u8], new: &[u8]) -> Result<(), u16> {
    let dir = unsafe { state().cwd };
    let mut entry = find_in_dir(unsafe { fat() }, dir, old).ok_or(ERR_FILE)?;
    let name83 = to_name83(new);
    with_fat(|f| f.rename_entry(&mut entry, name83))
}

pub fn copy_cwd(src: &[u8], dst: &[u8]) -> Result<usize, u16> {
    let mut buf = [0u8; 1024];
    let n = read_file_cwd(src, &mut buf)?;
    write_text_cwd(dst, &buf[..n])?;
    Ok(n)
}

pub fn del_pattern_cwd(pattern: &[u8]) -> Result<usize, u16> {
    let dir = unsafe { state().cwd };
    let mut names: [[u8; 13]; 16] = [[0; 13]; 16];
    let mut lens: [usize; 16] = [0; 16];
    let mut count = 0usize;
    let _ = unsafe { fat() }.for_each_dir_entry(dir, |e| {
        if count < 16 && !e.is_dir() && pattern_match(pattern, e) {
            let (n, nl) = e.short_name();
            let c = core::cmp::min(nl, 12);
            names[count][..c].copy_from_slice(&n[..c]);
            lens[count] = c;
            count += 1;
        }
    });
    let mut deleted = 0usize;
    for i in 0..count {
        if del_cwd(&names[i][..lens[i]]).is_ok() { deleted += 1; }
    }
    if deleted == 0 { return Err(ERR_FILE); }
    Ok(deleted)
}

pub fn name_matches(name: &[u8], pattern: &[u8]) -> bool {
    wild_match(pattern, name)
}

pub fn copy_pattern_cwd(pattern: &[u8], dst: &[u8]) -> Result<usize, u16> {
    let dir = unsafe { state().cwd };
    // if dst is existing dir, copy into it
    let dst_entry = find_in_dir(unsafe { fat() }, dir, dst);
    let dst_is_dir = dst_entry.map(|e| e.is_dir()).unwrap_or(false);
    let mut names: [[u8; 13]; 16] = [[0; 13]; 16];
    let mut lens: [usize; 16] = [0; 16];
    let mut count = 0usize;
    let _ = unsafe { fat() }.for_each_dir_entry(dir, |e| {
        if count < 16 && !e.is_dir() && pattern_match(pattern, e) {
            let (n, nl) = e.short_name();
            let c = core::cmp::min(nl, 12);
            names[count][..c].copy_from_slice(&n[..c]);
            lens[count] = c;
            count += 1;
        }
    });
    if count == 0 { return Err(ERR_FILE); }
    let mut copied=0usize;
    for i in 0..count {
        let src = &names[i][..lens[i]];
        if dst_is_dir {
            // copy into dir: read src then write as same name in dst dir
            let mut buf=[0u8;1024];
            let n = read_file_cwd(src, &mut buf)?;
            let dst_dir = dst_entry.unwrap().first_cluster;
            let name83 = to_name83(src);
            let mut entry = with_fat(|f| f.create_file(Some(dst_dir), name83, ATTR_ARCHIVE))?;
            with_fat(|f| f.write_file(&mut entry, 0, &buf[..n]).map(|_| ()))?;
            copied+=1;
        } else {
            if count > 1 { return Err(ERR_ACCESS); } // multiple sources need dir dest
            let n = copy_cwd(src, dst)?;
            return Ok(n);
        }
    }
    Ok(copied)
}


unsafe fn console() -> &'static mut Console {
    (*addr_of_mut!(CONSOLE)).as_mut().expect("consola DOS no inicializada")
}

unsafe fn try_console() -> Option<&'static mut Console> {
    (*addr_of_mut!(CONSOLE)).as_mut()
}

unsafe fn fat() -> &'static mut FatFs<alloc::boxed::Box<dyn crate::fs::BlockDevice>> {
    (*addr_of_mut!(FAT)).as_mut().expect("FAT DOS no inicializada")
}

unsafe fn state() -> &'static mut DosState {
    (*addr_of_mut!(STATE)).as_mut().expect("estado DOS no inicializado")
}

fn fat_err(_: FatError) -> u16 {
    ERR_ACCESS
}

fn with_fat<R>(f: impl FnOnce(&mut FatFs<alloc::boxed::Box<dyn crate::fs::BlockDevice>>) -> Result<R, FatError>) -> DosResult<R> {
    unsafe { f(fat()) }.map_err(fat_err)
}

fn ok(regs: &mut Regs, ax: u16) {
    regs.set_ax(ax);
    regs.rflags &= !CF;
}

fn fail(regs: &mut Regs, code: u16) {
    regs.set_ax(code);
    regs.rflags |= CF;
}

// ---------------------------------------------------------------------------
// Punteros FAR seg:off y memoria del "programa"
// ---------------------------------------------------------------------------

/// Bit alto de DS/ES: cuando esta puesto, el resto del campo es una direccion
/// lineal completa del nucleo (que vive en 1 MiB y no cabe en un seg:off de
/// 16 bits). Los punteros real-mode clasicos siguen usando `(seg << 4) + off`.
const FLAT_PTR_FLAG: u64 = 1 << 63;

fn far_ptr(seg: u64, off: u16) -> usize {
    if seg == 0 || seg == 0x10 {
        off as usize // selectores planos del nucleo: base 0
    } else if seg & FLAT_PTR_FLAG != 0 {
        (seg & !FLAT_PTR_FLAG) as usize + off as usize
    } else {
        ((seg as usize) << 4) + off as usize
    }
}

/// Inyecta un puntero a memoria del nucleo en DS:DX para las pruebas que
/// llaman al despachador Rust directamente (no se pueden cargar segmentos
/// arbitrarios en DS desde modo largo).
fn set_ptr(regs: &mut Regs, addr: usize) {
    regs.ds = FLAT_PTR_FLAG | addr as u64;
    regs.set_dx(0);
}

/// Lee una cadena terminada en `terminator` desde seg:off (maximo 128 bytes).
fn read_cstr(seg: u64, off: u16, terminator: u8) -> ([u8; 128], usize) {
    let base = far_ptr(seg, off);
    let mut buf = [0u8; 128];
    for i in 0..128 {
        let b = unsafe { read_volatile((base + i) as *const u8) };
        if b == terminator {
            return (buf, i);
        }
        buf[i] = b;
    }
    (buf, 128)
}

fn read_mem(seg: u64, off: u16, out: &mut [u8]) {
    let base = far_ptr(seg, off);
    unsafe {
        for (i, b) in out.iter_mut().enumerate() {
            *b = read_volatile((base + i) as *const u8);
        }
    }
}

fn write_mem(seg: u64, off: u16, data: &[u8]) {
    write_mem_abs(far_ptr(seg, off), data);
}

fn write_mem_abs(addr: usize, data: &[u8]) {
    unsafe {
        for (i, &b) in data.iter().enumerate() {
            write_volatile((addr + i) as *mut u8, b);
        }
    }
}

fn normalize_path(raw: &[u8], len: usize, out: &mut [u8; 128]) -> usize {
    let mut i = 0usize;
    let mut j = 0usize;
    if len >= 2 && raw[1] == b':' {
        i = 2; // se ignora la letra de unidad: todo el volumen es C:
    }
    while i < len && j < out.len() {
        let b = raw[i];
        let c = if b == b'/' { b'\\' } else { b.to_ascii_uppercase() };
        if c == b'\\' && j > 0 && out[j - 1] == b'\\' {
            i += 1;
            continue; // colapsar separadores repetidos
        }
        out[j] = c;
        j += 1;
        i += 1;
    }
    j
}

fn upper(b: u8) -> u8 {
    b.to_ascii_uppercase()
}

fn eq_upper(a: &[u8], b: &[u8]) -> bool {
    a.len() == b.len() && a.iter().zip(b.iter()).all(|(&x, &y)| upper(x) == upper(y))
}

fn lfn_ascii(entry: &DirEntry, out: &mut [u8; LFN_MAX]) -> usize {
    let mut n = 0usize;
    for i in 0..entry.lfn_len {
        let unit = entry.lfn[i];
        if unit == 0 || unit == 0xFFFF {
            break;
        }
        out[n] = if unit < 128 { upper(unit as u8) } else { b'?' };
        n += 1;
    }
    n
}

fn exact_name_match(comp: &[u8], entry: &DirEntry) -> bool {
    let (short, short_len) = entry.short_name();
    if eq_upper(comp, &short[..short_len]) {
        return true;
    }
    let mut lfn = [0u8; LFN_MAX];
    let n = lfn_ascii(entry, &mut lfn);
    eq_upper(comp, &lfn[..n])
}

/// Comodines DOS: `*` y `?`, comparacion insensible a mayusculas.
fn wild_match(pattern: &[u8], name: &[u8]) -> bool {
    let mut p = 0usize;
    let mut n = 0usize;
    let mut star: Option<usize> = None;
    let mut mark = 0usize;
    while n < name.len() {
        if p < pattern.len()
            && (pattern[p] == b'?' || (pattern[p] != b'*' && upper(pattern[p]) == upper(name[n])))
        {
            p += 1;
            n += 1;
        } else if p < pattern.len() && pattern[p] == b'*' {
            star = Some(p);
            p += 1;
            mark = n;
        } else if let Some(s) = star {
            p = s + 1;
            mark += 1;
            n = mark;
        } else {
            return false;
        }
    }
    while p < pattern.len() && pattern[p] == b'*' {
        p += 1;
    }
    p == pattern.len()
}

fn pattern_match(comp: &[u8], entry: &DirEntry) -> bool {
    let (short, short_len) = entry.short_name();
    if wild_match(comp, &short[..short_len]) {
        return true;
    }
    let mut lfn = [0u8; LFN_MAX];
    let n = lfn_ascii(entry, &mut lfn);
    wild_match(comp, &lfn[..n])
}

fn find_in_dir(fat: &mut FatFs<alloc::boxed::Box<dyn crate::fs::BlockDevice>>, dir: Option<u32>, comp: &[u8]) -> Option<DirEntry> {
    let mut found = None;
    let _ = fat.for_each_dir_entry(dir, |e| {
        if found.is_none() && exact_name_match(comp, e) {
            found = Some(*e);
        }
    });
    found
}

fn to_name83(comp: &[u8]) -> [u8; 11] {
    let mut name = [b' '; 8];
    let mut ext = [b' '; 3];
    let dot = comp.iter().position(|&b| b == b'.');
    let (npart, epart): (&[u8], &[u8]) = match dot {
        Some(d) => (&comp[..d], &comp[d + 1..]),
        None => (comp, &[]),
    };
    for (i, &b) in npart.iter().take(8).enumerate() {
        let c = upper(b);
        name[i] = if (0x20..=0x7E).contains(&c) && c != b'.' {
            c
        } else {
            b'_'
        };
    }
    for (i, &b) in epart.iter().take(3).enumerate() {
        let c = upper(b);
        ext[i] = if (0x20..=0x7E).contains(&c) && c != b'.' {
            c
        } else {
            b'_'
        };
    }
    let mut out = [b' '; 11];
    out[..8].copy_from_slice(&name);
    out[8..11].copy_from_slice(&ext);
    out
}

/// Resuelve una ruta DOS. Si `find_last` es falso busca la ultima componente;
/// si es verdadero devuelve su directorio padre y el patron (findfirst/create).
fn resolve_path(
    fat: &mut FatFs<alloc::boxed::Box<dyn crate::fs::BlockDevice>>,
    state: &mut DosState,
    seg: u64,
    off: u16,
    find_last: bool,
) -> DosResult<Resolved> {
    let (raw, len) = read_cstr(seg, off, 0);
    let mut path = [0u8; 128];
    let plen = normalize_path(&raw, len, &mut path);
    let absolute = plen > 0 && path[0] == b'\\';
    let mut dir = if absolute { None } else { state.cwd };
    let mut i = if absolute { 1 } else { 0 };
    let mut comp_start = 0usize;
    let mut comp_len = 0usize;

    loop {
        while i < plen && path[i] == b'\\' {
            i += 1;
        }
        if i >= plen {
            return Ok(Resolved {
                parent: dir,
                entry: None,
                name83: [b' '; 11],
                component: [0; 128],
                component_start: comp_start,
                component_len: comp_len,
            });
        }
        comp_start = i;
        while i < plen && path[i] != b'\\' {
            i += 1;
        }
        comp_len = i - comp_start;
        let comp = &path[comp_start..comp_start + comp_len];
        let mut component = [0u8; 128];
        component[..comp_len].copy_from_slice(comp);
        let last = i >= plen;

        if comp_len == 1 && comp[0] == b'.' {
            continue;
        }
        if comp_len == 2 && comp[0] == b'.' && comp[1] == b'.' {
            dir = match dir {
                Some(c) => with_fat(|f| f.parent_of(c))?,
                None => None,
            };
            state.cwd = dir;
            state.cwd_parent = match dir {
                Some(c) => with_fat(|f| f.parent_of(c))?,
                None => None,
            };
            continue;
        }

        if last && find_last {
            return Ok(Resolved {
                parent: dir,
                entry: None,
                name83: to_name83(comp),
                component,
                component_start: comp_start,
                component_len: comp_len,
            });
        }

        let entry = find_in_dir(fat, dir, comp).ok_or(ERR_FILE)?;
        if last {
            return Ok(Resolved {
                parent: dir,
                entry: Some(entry),
                name83: entry.name83,
                component,
                component_start: comp_start,
                component_len: comp_len,
            });
        }
        if !entry.is_dir() {
            return Err(ERR_PATH);
        }
        let parent = dir;
        state.cwd = Some(entry.first_cluster);
        state.cwd_parent = with_fat(|f| f.parent_of(entry.first_cluster))?;
        dir = Some(entry.first_cluster);
        let _ = parent;
    }
}

fn alloc_handle(state: &mut DosState, entry: DirEntry, flags: u8) -> DosResult<u8> {
    for (i, slot) in state.handles.iter_mut().enumerate() {
        if slot.is_none() {
            *slot = Some(FileHandle { entry, pos: 0, flags });
            return Ok(i as u8);
        }
    }
    Err(ERR_ACCESS)
}

// ---------------------------- FCB (portado de fcbfns.c de FreeDOS) ----------
const FCB_NAME: usize = 0x01;
const FCB_BLOCK: usize = 0x0C;
const FCB_RECSZ: usize = 0x0E;
const FCB_SIZE: usize = 0x10;
const FCB_DATE: usize = 0x14;
const FCB_TIME: usize = 0x16;
const FCB_CREC: usize = 0x20;
const FCB_RREC: usize = 0x21;

static mut DPB_BUF: [u8; 0x21] = [0; 0x21];
static mut LOL_BUF: [u8; 0x30] = [0; 0x30];

fn m_rd8(a: usize) -> u8 { unsafe { core::ptr::read_volatile(a as *const u8) } }
fn m_rd16(a: usize) -> u16 { m_rd8(a) as u16 | ((m_rd8(a + 1) as u16) << 8) }
fn m_rd32(a: usize) -> u32 { m_rd16(a) as u32 | ((m_rd16(a + 2) as u32) << 16) }
fn m_wr8(a: usize, v: u8) { unsafe { core::ptr::write_volatile(a as *mut u8, v) } }
fn m_wr16(a: usize, v: u16) { m_wr8(a, v as u8); m_wr8(a + 1, (v >> 8) as u8) }
fn m_wr32(a: usize, v: u32) { m_wr16(a, v as u16); m_wr16(a + 2, (v >> 16) as u16) }

fn fcb_name83(a: usize) -> [u8; 11] {
    let mut n = [b' '; 11];
    for i in 0..11 { n[i] = m_rd8(a + FCB_NAME + i); }
    n
}
fn fcb_check_drive(a: usize) -> bool { let d = m_rd8(a); d == 0 || d == 3 } // solo C:
fn n83_to_ascii(n83: &[u8; 11]) -> ([u8; 13], usize) {
    let mut o = [0u8; 13];
    let mut n = 0usize;
    let mut ne = 8usize;
    while ne > 0 && n83[ne - 1] == b' ' { ne -= 1; }
    for i in 0..ne { o[n] = n83[i]; n += 1; }
    let mut ee = 3usize;
    while ee > 0 && n83[8 + ee - 1] == b' ' { ee -= 1; }
    if ee > 0 { o[n] = b'.'; n += 1; for i in 0..ee { o[n] = n83[8 + i]; n += 1; } }
    (o, n)
}
fn fcb_pattern(a: usize) -> ([u8; 13], usize) {
    let n83 = fcb_name83(a);
    let mut out = [0u8; 13];
    let mut n = 0usize;
    let mut ne = 8usize;
    while ne > 0 && n83[ne - 1] == b' ' { ne -= 1; }
    for i in 0..ne { out[n] = n83[i]; n += 1; }
    let mut ee = 3usize;
    while ee > 0 && n83[8 + ee - 1] == b' ' { ee -= 1; }
    if ee > 0 { out[n] = b'.'; n += 1; for i in 0..ee { out[n] = n83[8 + i]; n += 1; } }
    if n == 0 { out[0] = b'*'; n = 1; }
    (out, n)
}
fn dos_packed_date(s: &DosState) -> u16 {
    (((s.date.year.saturating_sub(1980)) as u16) << 9) | (((s.date.month as u16) & 0xF) << 5) | ((s.date.day as u16) & 0x1F)
}
fn dos_packed_time(s: &DosState) -> u16 {
    (((s.clock.hour as u16) & 0x1F) << 11) | (((s.clock.minute as u16) & 0x3F) << 5) | ((s.clock.second as u16 / 2) & 0x1F)
}
fn fcb_set_entry(a: usize, e: &DirEntry) {
    m_wr32(a + FCB_SIZE, e.size);
    let s = unsafe { state() };
    m_wr16(a + FCB_DATE, dos_packed_date(s));
    m_wr16(a + FCB_TIME, dos_packed_time(s));
}
fn fcb_recsz(a: usize) -> u32 { let r = m_rd16(a + FCB_RECSZ); if r == 0 { 128 } else { r as u32 } }

fn fcb_open(regs: &mut Regs, create: bool) {
    let a = far_ptr(regs.ds, regs.dx());
    if !fcb_check_drive(a) { regs.set_al(0xFF); return; }
    let n83 = fcb_name83(a);
    let parent = unsafe { state().cwd };
    if create {
        match with_fat(|f| f.create_file(parent, n83, ATTR_ARCHIVE)) {
            Ok(e) => { fcb_set_entry(a, &e); m_wr16(a + FCB_BLOCK, 0); m_wr8(a + FCB_CREC, 0); regs.set_al(0); }
            Err(_) => regs.set_al(0xFF),
        }
    } else {
        let (nm, nl) = n83_to_ascii(&n83);
        match unsafe { find_in_dir(fat(), parent, &nm[..nl]) } {
            Some(e) => { fcb_set_entry(a, &e); m_wr16(a + FCB_BLOCK, 0); m_wr8(a + FCB_CREC, 0); regs.set_al(0); }
            None => regs.set_al(0xFF),
        }
    }
}

fn fcb_close(regs: &mut Regs) {
    let a = far_ptr(regs.ds, regs.dx());
    if !fcb_check_drive(a) { regs.set_al(0xFF); return; }
    let n83 = fcb_name83(a);
    let (nm, nl) = n83_to_ascii(&n83);
    if let Some(e) = unsafe { find_in_dir(fat(), state().cwd, &nm[..nl]) } { fcb_set_entry(a, &e); }
    regs.set_al(0);
}

fn fcb_find(regs: &mut Regs, first: bool) {
    let a = far_ptr(regs.ds, regs.dx());
    if !fcb_check_drive(a) { regs.set_al(0xFF); return; }
    if first {
        let (pat, plen) = fcb_pattern(a);
        let mut find = FindState::new();
        find.active = true;
        find.dir = unsafe { state().cwd };
        find.pattern[..plen].copy_from_slice(&pat[..plen]);
        find.pattern_len = plen;
        find.attr_mask = crate::fs::fat::ATTR_READ_ONLY | crate::fs::fat::ATTR_HIDDEN | crate::fs::fat::ATTR_SYSTEM | ATTR_DIRECTORY | ATTR_ARCHIVE;
        find.index = 0;
        unsafe { state().find = find };
    }
    match find_next_entry(unsafe { state() }) {
        Ok(e) => { fill_fcb_dta(&e, a); regs.set_al(0); }
        Err(_) => regs.set_al(0xFF),
    }
}

fn fill_fcb_dta(e: &DirEntry, fcb_a: usize) {
    let dta = unsafe { state().dta };
    m_wr8(dta, 0); // unidad por defecto
    let mut o = dta + 1;
    for i in 0..11 { m_wr8(o + i, e.name83[i]); }
    o += 11;
    m_wr8(o, e.attr); o += 1;
    m_wr8(o, 0); o += 1;      // case
    m_wr16(o, 0); o += 2;     // crtimems
    m_wr16(o, 0); o += 2;     // crtime
    m_wr16(o, 0); o += 2;     // crdate
    m_wr16(o, 0); o += 2;     // accdate
    m_wr16(o, 0); o += 2;     // start_high
    let s = unsafe { state() };
    m_wr16(o, dos_packed_time(s)); o += 2;
    m_wr16(o, dos_packed_date(s)); o += 2;
    m_wr16(o, e.first_cluster as u16); o += 2;
    m_wr32(o, e.size);
    let _ = fcb_a;
}

fn fcb_delete(regs: &mut Regs) {
    let a = far_ptr(regs.ds, regs.dx());
    if !fcb_check_drive(a) { regs.set_al(0xFF); return; }
    let (pat, plen) = fcb_pattern(a);
    let parent = unsafe { state().cwd };
    let mut victims: [Option<DirEntry>; 32] = [None; 32];
    let mut n = 0usize;
    let _ = with_fat(|f| f.for_each_dir_entry(parent, |e| {
        if n < 32 && !e.is_dir() && !e.is_volume_label() && pattern_match(&pat[..plen], e) { victims[n] = Some(*e); n += 1; }
    }));
    let mut deleted = 0usize;
    for slot in victims.iter().flatten() {
        if with_fat(|f| f.delete_entry(slot)).is_ok() { deleted += 1; }
    }
    regs.set_al(if deleted > 0 { 0 } else { 0xFF });
}

fn fcb_rename(regs: &mut Regs) {
    let a = far_ptr(regs.ds, regs.dx());
    if !fcb_check_drive(a) { regs.set_al(0xFF); return; }
    let old83 = fcb_name83(a);
    let mut new83 = [b' '; 11];
    for i in 0..11 { new83[i] = m_rd8(a + 0x11 + i); }
    let parent = unsafe { state().cwd };
    let (onm, onl) = n83_to_ascii(&old83);
    match unsafe { find_in_dir(fat(), parent, &onm[..onl]) } {
        Some(mut e) => match with_fat(|f| f.rename_entry(&mut e, new83)) {
            Ok(_) => regs.set_al(0),
            Err(_) => regs.set_al(0xFF),
        },
        None => regs.set_al(0xFF),
    }
}

fn fcb_rw_at(a: usize, entry: &mut DirEntry, pos: u32, recsz: u32, write: bool) -> u8 {
    let dta = unsafe { state().dta };
    let chunk = core::cmp::min(recsz, 128) as usize;
    let mut tmp = [0u8; 128];
    if write {
        for i in 0..chunk { tmp[i] = m_rd8(dta + i); }
        match with_fat(|f| f.write_file(entry, pos, &tmp[..chunk])) {
            Ok(n) if n == chunk => 0,
            Ok(n) => { let mut sp = crate::arch::serial::SerialPort::com1(); let _ = core::fmt::Write::write_fmt(&mut sp, format_args!("[FCB] write corto {} de {}\n", n, chunk)); 1 }
            Err(e) => { let mut sp = crate::arch::serial::SerialPort::com1(); let _ = core::fmt::Write::write_fmt(&mut sp, format_args!("[FCB] write error {:?}\n", e)); 1 }
        }
    } else {
        match with_fat(|f| f.read_file(entry, pos, &mut tmp[..chunk])) {
            Ok(n) if n == chunk => { for i in 0..chunk { m_wr8(dta + i, tmp[i]); } 0 }
            Ok(0) => 1,
            Ok(n) => { for i in 0..n { m_wr8(dta + i, tmp[i]); } 3 }
            Err(_) => 1,
        }
    }
}

fn fcb_rw(regs: &mut Regs, write: bool, random: bool) {
    let a = far_ptr(regs.ds, regs.dx());
    if !fcb_check_drive(a) { regs.set_al(0xFF); return; }
    let n83 = fcb_name83(a);
    let parent = unsafe { state().cwd };
    let (nm, nl) = n83_to_ascii(&n83);
    let mut entry = match unsafe { find_in_dir(fat(), parent, &nm[..nl]) } { Some(e) => e, None => { regs.set_al(1); return; } };
    let recsz = fcb_recsz(a);
    if random {
        let rec = m_rd32(a + FCB_RREC);
        let al = fcb_rw_at(a, &mut entry, rec.wrapping_mul(recsz), recsz, write);
        regs.set_al(al);
        if al != 1 { m_wr32(a + FCB_RREC, rec.wrapping_add(1)); }
    } else {
        let block = m_rd16(a + FCB_BLOCK) as u32;
        let crec = m_rd8(a + FCB_CREC) as u32;
        let rec = block.wrapping_mul(128).wrapping_add(crec);
        let al = fcb_rw_at(a, &mut entry, rec.wrapping_mul(recsz), recsz, write);
        regs.set_al(al);
        if al == 0 || al == 3 {
            let mut cr = crec + 1;
            if cr >= 128 { cr = 0; m_wr16(a + FCB_BLOCK, (block as u16).wrapping_add(1)); }
            m_wr8(a + FCB_CREC, cr as u8);
        }
    }
}

fn fcb_block(regs: &mut Regs, write: bool) {
    let a = far_ptr(regs.ds, regs.dx());
    if !fcb_check_drive(a) { regs.set_al(0xFF); return; }
    let n83 = fcb_name83(a);
    let parent = unsafe { state().cwd };
    let (nm, nl) = n83_to_ascii(&n83);
    let mut entry = match unsafe { find_in_dir(fat(), parent, &nm[..nl]) } { Some(e) => e, None => { regs.set_al(1); return; } };
    let recsz = fcb_recsz(a);
    let start = m_rd32(a + FCB_RREC);
    let want = regs.cx() as u32;
    let mut done = 0u32;
    while done < want {
        let al = fcb_rw_at(a, &mut entry, start.wrapping_add(done).wrapping_mul(recsz), recsz, write);
        if al == 1 { break; }
        done += 1;
    }
    m_wr32(a + FCB_RREC, start.wrapping_add(done));
    regs.set_cx(done as u16);
    regs.set_al(if done == want { 0 } else { 1 });
}

fn fcb_get_size(regs: &mut Regs) {
    let a = far_ptr(regs.ds, regs.dx());
    let size = m_rd32(a + FCB_SIZE);
    let recsz = fcb_recsz(a);
    m_wr32(a + FCB_RREC, size / recsz);
    regs.set_al(0);
}

fn fcb_set_random(regs: &mut Regs) {
    let a = far_ptr(regs.ds, regs.dx());
    let block = m_rd16(a + FCB_BLOCK) as u32;
    let crec = m_rd8(a + FCB_CREC) as u32;
    m_wr32(a + FCB_RREC, block.wrapping_mul(128).wrapping_add(crec));
    regs.set_al(0);
}

fn create_handle(regs: &mut Regs, exclusive: bool) {
    let s = unsafe { state() };
    let r = match resolve_path(unsafe { fat() }, s, regs.ds, regs.dx(), true) {
        Ok(v) => v,
        Err(e) => { fail(regs, e); return; }
    };
    if exclusive {
        let exists = unsafe { find_in_dir(fat(), r.parent, &r.name83) }.is_some();
        if exists { fail(regs, 0x50); return; } // FILE EXISTS
    }
    let attr = (regs.cx() as u8) | ATTR_ARCHIVE;
    let entry = match with_fat(|f| f.create_file(r.parent, r.name83, attr)) {
        Ok(e) => e,
        Err(e) => { fail(regs, e); return; }
    };
    match alloc_handle(unsafe { state() }, entry, 2) {
        Ok(h) => ok(regs, h as u16),
        Err(e) => fail(regs, e),
    }
}

fn alloc_handle_existing(state: &mut DosState, fh: FileHandle) -> Option<u8> {
    for (i, slot) in state.handles.iter_mut().enumerate() {
        if slot.is_none() { *slot = Some(fh); return Some(i as u8); }
    }
    None
}

fn dos_time(state: &DosState) -> u16 {
    ((state.clock.hour as u16) << 11)
        | ((state.clock.minute as u16) << 5)
        | ((state.clock.second / 2) as u16)
}

fn dos_date(state: &DosState) -> u16 {
    ((state.date.year.saturating_sub(1980)) << 9)
        | ((state.date.month as u16) << 5)
        | state.date.day as u16
}

fn fill_dta(state: &DosState, entry: &DirEntry, search_attr: u8) {
    let base = state.dta;
    write_mem_abs(base, &[search_attr]);
    write_mem_abs(base + 0x15, &[entry.attr]);
    write_mem_abs(base + 0x16, &dos_time(state).to_le_bytes());
    write_mem_abs(base + 0x18, &dos_date(state).to_le_bytes());
    write_mem_abs(base + 0x1A, &entry.size.to_le_bytes());
    let (short, len) = entry.short_name();
    let mut name = [0u8; 12];
    name[..len].copy_from_slice(&short[..len]);
    write_mem_abs(base + 0x1E, &name);
}

fn find_next_entry(state: &mut DosState) -> DosResult<DirEntry> {
    let dir = state.find.dir;
    let start = state.find.index;
    let pattern_len = state.find.pattern_len;
    let mut pattern = [0u8; 128];
    pattern[..pattern_len].copy_from_slice(&state.find.pattern[..pattern_len]);
    let mask = state.find.attr_mask;

    let mut idx = 0usize;
    let mut found = None;
    with_fat(|f| {
        f.for_each_dir_entry(dir, |e| {
            if e.is_volume_label() {
                return;
            }
            let attr_ok = if mask & ATTR_DIRECTORY != 0 {
                e.is_dir()
            } else {
                !e.is_dir()
            };
            if idx >= start && attr_ok && pattern_match(&pattern[..pattern_len], e) {
                found = Some(*e);
            }
            idx += 1;
        })
    })?;
    state.find.index = idx;
    found.ok_or(ERR_NO_MORE)
}

/// Acceso a sectores crudos del disco (servicios INT 13h del emulador).
pub fn disk_total_sectors() -> u32 { unsafe { fat().bpb().total_sectors } }

/// Memoria DOS para DPMI (INT 31h/0100h): devuelve el segmento real.
pub fn set_exit_code(c: u8) { unsafe { state().exit_code = c; } }
pub fn get_exit_code() -> u8 { unsafe { state().exit_code } }

pub fn dpmi_alloc_dos(paras: u16) -> Option<u16> {
    let s = unsafe { state() };
    s.mcb.alloc(paras, s.psp_seg)
}
pub fn dpmi_free_dos(seg: u16) -> bool { unsafe { state().mcb.free(seg) } }
pub fn dpmi_resize_dos(seg: u16, paras: u16) -> bool { unsafe { state().mcb.resize(seg, paras) } }

pub fn read_disk_raw(lba: u64, buf: &mut [u8; 512]) -> Result<(), u16> {
    unsafe { fat() }.device_mut().read_sector(lba, buf).map_err(|_| ERR_ACCESS)
}
pub fn write_disk_raw(lba: u64, data: &[u8; 512]) -> Result<(), u16> {
    unsafe { fat() }.device_mut().write_sector(lba, data).map_err(|_| ERR_ACCESS)
}

pub fn vector_linear(n: u8) -> usize { unsafe { state().vectors[n as usize] as usize } }

fn encode_far(value: usize, seg: &mut u64, off: &mut u16) {
    if value <= 0xFFFF {
        *seg = 0;
        *off = value as u16;
    } else {
        *seg = FLAT_PTR_FLAG | value as u64;
        *off = 0;
    }
}

/// Inversa de `far_ptr`, usada por las pruebas para comprobar punteros.
fn decode_far(seg: u64, off: u16) -> usize {
    far_ptr(seg, off)
}

/// Punto de entrada comun:Realiza el despacho AH de INT 21h.
pub fn dispatch(regs: &mut Regs) {
    let function = regs.ah();
    match function {
        0x00 | 0x4C => {
            unsafe { state().exit_code = regs.al() };
            ok(regs, 0);
        }
        0x01 => {
            // No hay teclado instalado hasta el Hito 3: devuelve NUL.
            regs.set_al(0);
            ok(regs, regs.al() as u16);
        }
        0x02 => {
            let b = regs.dl_byte();
            gui_capture_push_byte(b);
            if let Some(c)=unsafe{try_console()} { c.put_byte(b); }
            ok(regs, 0);
        }
        0x06 => {
            if regs.dl_byte() == 0xFF {
                regs.set_al(0); // ningun caracter disponible
            } else if regs.dl_byte() != 0 {
                let b = regs.dl_byte();
                gui_capture_push_byte(b);
                if let Some(c)=unsafe{try_console()} { c.put_byte(b); }
            }
            ok(regs, regs.al() as u16);
        }
        0x09 => {
            let (buf, len) = read_cstr(regs.ds, regs.dx(), b'$');
            gui_capture_push_slice(&buf[..len]);
            if let Some(c)=unsafe{try_console()} { c.write_bytes(&buf[..len]); }
            ok(regs, 0);
        }
        0x0A => {
            // Entrada no bloqueante: linea vacia, como en un teclado aun no
            // inicializado. El Hito 3 conectara esta funcion al PS/2.
            let base = far_ptr(regs.ds, regs.dx());
            write_mem_abs(base + 1, &[0, b'\r']);
            if let Some(c)=unsafe{try_console()} { c.put_byte(b'\r'); c.put_byte(b'\n'); }
            ok(regs, 0);
        }
        0x0B | 0x0C => {
            regs.set_al(0xFF);
            ok(regs, 0xFF);
        }
        0x0D => { ok(regs, 0); }
        0x0E => {
            if let Some(c)=unsafe{try_console()} { c.put_byte(regs.al()); }
            ok(regs, regs.al() as u16);
        }
        0x19 => {
            regs.set_al(2); // C:
            ok(regs, 2);
        }
        0x1B => { regs.set_al(1); regs.set_cx(512); regs.set_dx(0xFFFF); ok(regs, 1); }
        0x1C => { regs.set_al(1); regs.set_cx(512); regs.set_dx(0xFFFF); ok(regs, 1); }
        0x1A => {
            unsafe { state().dta = far_ptr(regs.ds, regs.dx()) };
            ok(regs, 0);
        }
        0x0F => fcb_open(regs, false),
        0x10 => fcb_close(regs),
        0x11 => fcb_find(regs, true),
        0x12 => fcb_find(regs, false),
        0x13 => fcb_delete(regs),
        0x14 => fcb_rw(regs, false, false),
        0x15 => fcb_rw(regs, true, false),
        0x16 => fcb_open(regs, true),
        0x17 => fcb_rename(regs),
        0x21 => fcb_rw(regs, false, true), // random read (reemplaza el stub de "imprimir")
        0x22 => fcb_rw(regs, true, true),
        0x23 => fcb_get_size(regs),
        0x24 => fcb_set_random(regs),
        0x27 => fcb_block(regs, false),
        0x28 => fcb_block(regs, true),
        0x25 => {
            let int_num = regs.al() as usize;
            unsafe { state().vectors[int_num] = far_ptr(regs.ds, regs.dx()) as u64 };
            ok(regs, 0);
        }
        0x2A => {
            let s = unsafe { state() };
            regs.set_ax(s.date.year);
            regs.set_cx(((s.date.month as u16) << 8) | s.date.day as u16);
            regs.set_dx(s.date.weekday as u16);
            ok(regs, s.date.year);
        }
        0x2B => {
            let s = unsafe { state() };
            s.date.year = regs.cx();
            s.date.month = (regs.dx() >> 8) as u8;
            s.date.day = regs.dx() as u8;
            ok(regs, 0);
        }
        0x2C => {
            let s = unsafe { state() };
            regs.set_cx(((s.clock.hour as u16) << 8) | s.clock.minute as u16);
            regs.set_dx(((s.clock.second as u16) << 8) | (s.clock.hundredths as u16 / 10));
            ok(regs, 0);
        }
        0x2D => {
            let s = unsafe { state() };
            s.clock.hour = (regs.cx() >> 8) as u8;
            s.clock.minute = regs.cx() as u8;
            s.clock.second = (regs.dx() >> 8) as u8;
            s.clock.hundredths = (regs.dx() as u8).saturating_mul(10);
            ok(regs, 0);
        }
        0x2E => { ok(regs, 0); } // set verify flag (no-op)
        0x31 => { ok(regs, 0); } // TSR keep (stub)
        0x34 => { regs.es = 0; regs.set_bx(0); ok(regs, 0); } // InDOS pointer (stub)
        0x2F => {
            let dta = unsafe { state().dta };
            let mut seg = 0u64;
            let mut off = 0u16;
            encode_far(dta, &mut seg, &mut off);
            regs.es = seg;
            regs.set_bx(off);
            ok(regs, 0);
        }
        0x30 => {
            ok(regs, 0x0A07); // DOS 7.10: AL=major(7), AH=minor(10)
            regs.set_bx(0);
        }
        0x33 => {
            if regs.al() == 0 { regs.set_dx(if unsafe{BREAK_FLAG}{1}else{0}); ok(regs, 0); }
            else if regs.al() == 1 { unsafe { BREAK_FLAG = regs.dl_byte()!=0; } ok(regs, 0); }
            else { ok(regs, 0); }
        }
        0x44 => { // IOCTL
            let sub = regs.al();
            let h = regs.bx();
            match sub {
                0x00 => { // get device info
                    let dx: u16 = if h <= 4 { 0x80D3 } else { 0x0002 }; // CON (char, in/out) o unidad C:
                    regs.set_dx(dx); regs.set_ax(dx); ok(regs, 0);
                }
                0x01 => { ok(regs, 0); } // set device info (ignorado)
                0x06 | 0x07 => { regs.set_ax(0x00FF); ok(regs, 0); } // input/output status: listo
                0x08 => { regs.set_ax(1); ok(regs, 0); } // block device: fijo
                _ => { regs.set_ax(0); regs.set_dx(0); ok(regs, 0); }
            }
        }
        0x35 => {
            let int_num = regs.al() as usize;
            let mut seg = 0u64;
            let mut off = 0u16;
            let vec = unsafe { state().vectors[int_num] } as usize;
            if int_num == 0x34 {
                // InDOS flag pointer: 0070:0000 -> byte 0 (nunca "en DOS")
                seg = 0x0070; off = 0x0000;
            } else if vec == 0 { seg = 0xFFFF; off = 0x0000; }
            else if crate::dos::emu86::session_active() {
                // direccion real-mode equivalente (los programas no entienden FLAT)
                seg = ((vec >> 4) & 0xFFFF) as u64;
                off = (vec & 0xF) as u16;
            } else { encode_far(vec, &mut seg, &mut off); }
            regs.es = seg;
            regs.set_bx(off);
            ok(regs, 0);
        }
        0x36 => {
            let bps = unsafe { fat().bpb().bytes_per_sector };
            let spc = unsafe { fat().bpb().sectors_per_cluster as u16 };
            let clusters = unsafe { fat().bpb().cluster_count };
            let free = match with_fat(|f| f.count_free_clusters()) {
                Ok(v) => min(v, 0xFFFF) as u16,
                Err(e) => {
                    fail(regs, e);
                    return;
                }
            };
            regs.set_bx(free);
            regs.set_cx(bps);
            regs.set_dx(min(clusters, 0xFFFF) as u16);
            ok(regs, spc);
        }
        0x39 => {
            // MKDIR
            let s = unsafe { state() };
            let r = match resolve_path(unsafe { fat() }, s, regs.ds, regs.dx(), true) {
                Ok(v) => v,
                Err(e) => {
                    fail(regs, e);
                    return;
                }
            };
            // `name83` tiene 11 bytes con espacios de relleno; `find_in_dir`
            // espera el componente tal cual (`INT21DIR`), sin relleno.
            if find_in_dir(unsafe { fat() }, r.parent, r.path_component()).is_some() {
                fail(regs, ERR_ACCESS);
                return;
            }
            match with_fat(|f| f.create_dir(r.parent, r.name83)) {
                Ok(_) => ok(regs, 0),
                Err(e) => fail(regs, e),
            }
        }
        0x3A => {
            // RMDIR
            let s = unsafe { state() };
            let r = match resolve_path(unsafe { fat() }, s, regs.ds, regs.dx(), false) {
                Ok(v) => v,
                Err(e) => {
                    fail(regs, e);
                    return;
                }
            };
            let entry = match r.entry {
                Some(e) if e.is_dir() => e,
                _ => {
                    fail(regs, ERR_PATH);
                    return;
                }
            };
            match with_fat(|f| f.delete_entry(&entry)) {
                Ok(_) => ok(regs, 0),
                Err(e) => fail(regs, e),
            }
        }
        0x3B => {
            // CHDIR
            let s = unsafe { state() };
            let r = match resolve_path(unsafe { fat() }, s, regs.ds, regs.dx(), false) {
                Ok(v) => v,
                Err(e) => {
                    fail(regs, e);
                    return;
                }
            };
            let new_dir = match r.entry {
                Some(e) if e.is_dir() => Some(e.first_cluster),
                None => None,
                _ => {
                    fail(regs, ERR_PATH);
                    return;
                }
            };
            let parent = match new_dir {
                Some(c) => match with_fat(|f| f.parent_of(c)) {
                    Ok(p) => p,
                    Err(e) => {
                        fail(regs, e);
                        return;
                    }
                },
                None => None,
            };
            let s = unsafe { state() };
            s.cwd = new_dir;
            s.cwd_parent = parent;
            // guardar nombre simple para display
            s.cwd_name = [0;13]; s.cwd_name_len = 0;
            if let Some(e)=r.entry { let (n,nl)=e.short_name(); let c=core::cmp::min(nl,12); s.cwd_name[..c].copy_from_slice(&n[..c]); s.cwd_name_len=c; }
            ok(regs, 0);
        }
        0x03 => { ok(regs, 0); } // AUX input (sin dispositivo)
        0x04 => { ok(regs, 0); } // AUX output
        0x05 => { ok(regs, 0); } // printer output
        0x45 => { // DUP handle
            let idx = regs.bx() as usize;
            let h = unsafe { state() };
            let src = if idx < MAX_HANDLES { h.handles[idx] } else { None };
            match src {
                Some(fh) => match alloc_handle_existing(unsafe { state() }, fh) {
                    Some(nh) => ok(regs, nh as u16),
                    None => fail(regs, ERR_ACCESS),
                },
                None => fail(regs, ERR_BAD_HANDLE),
            }
        }
        0x46 => { // DUP2: CX = destino
            let idx = regs.bx() as usize;
            let dst = regs.cx() as usize;
            let st = unsafe { state() };
            if idx >= MAX_HANDLES || dst >= MAX_HANDLES { fail(regs, ERR_BAD_HANDLE); }
            else {
                let src = st.handles[idx];
                match src {
                    Some(fh) => { st.handles[dst] = Some(fh); ok(regs, 0); }
                    None => fail(regs, ERR_BAD_HANDLE),
                }
            }
        }
        0x50 => { // SET PSP
            unsafe { state().psp_seg = regs.bx(); }
            ok(regs, 0);
        }
        0x51 => { // GET PSP
            let psp = unsafe { state().psp_seg };
            ok(regs, psp);
        }
        0x59 => { // GET EXTENDED ERROR
            regs.set_bx(0); regs.set_cx(0); regs.set_dx(0);
            ok(regs, 0);
        }
        0x61 => { ok(regs, 0); } // sin usar
        0x62 => {
            let psp = unsafe { state().psp_seg };
            ok(regs, psp);
        }
        0x0B => { // CHECK INPUT STATUS (kernel: sin consola pendiente)
            ok(regs, 0);
        }
        0x29 => { // PARSE FILENAME (FCB, portado de FcbParseFname de FreeDOS)
            let src = far_ptr(regs.ds, regs.si()) as *const u8;
            let dst = far_ptr(regs.es, regs.di()) as *mut u8;
            let rd = |o: usize| unsafe { core::ptr::read_volatile(src.add(o)) };
            let sep = |c: u8| matches!(c, 0 | b' ' | b'\t' | b',' | b';' | b'=' | b'+' | b'/' | b'[' | b']' | b'<' | b'>' | b'|' | b'"' | b':' | b'.');
            let mut i = 0usize;
            while matches!(rd(i), b' ' | b'\t' | b',' | b';' | b'=' | b'+' | b'/' | b'[' | b']' | b'<' | b'>' | b'|' | b'"') { i += 1; }
            let mut al: u8 = 0;
            if rd(i + 1) == b':' {
                let d = rd(i).to_ascii_uppercase();
                if (b'A'..=b'Z').contains(&d) { i += 2; } else { al = 0xFF; }
            }
            let mut name = [b' '; 11];
            let mut wild = false;
            let mut n = 0usize;
            while n < 8 {
                let c = rd(i);
                if sep(c) { break; }
                if c == b'*' { for k in n..8 { name[k] = b'?'; } wild = true; i += 1; n = 8; break; }
                if c == b'?' { wild = true; }
                name[n] = c.to_ascii_uppercase(); n += 1; i += 1;
            }
            while !sep(rd(i)) { i += 1; }
            if rd(i) == b'.' {
                i += 1;
                let mut e = 0usize;
                while e < 3 {
                    let c = rd(i);
                    if sep(c) { break; }
                    if c == b'*' { for k in e..3 { name[8 + k] = b'?'; } wild = true; i += 1; e = 3; break; }
                    if c == b'?' { wild = true; }
                    name[8 + e] = c.to_ascii_uppercase(); e += 1; i += 1;
                }
            }
            if al == 0 { al = if wild { 1 } else { 0 }; }
            for k in 0..11 { unsafe { core::ptr::write_volatile(dst.add(k), name[k]); } }
            regs.rsi = regs.si().wrapping_add(i as u16) as u64;
            regs.set_al(al);
        }
        0x37 => { // SWITCH CHARACTER
            match regs.al() {
                0x00 => { let sw = unsafe { state().switchar }; regs.set_dx((regs.dx() & 0xFF00) | sw as u16); ok(regs, 0); }
                0x01 => { unsafe { state().switchar = regs.dl_byte(); } ok(regs, 0); }
                _ => fail(regs, ERR_FUNC),
            }
        }
        0x38 => { // COUNTRY INFO
            let dx = regs.dx();
            if dx == 0xFFFF { ok(regs, 1); }
            else {
                let addr = far_ptr(regs.ds, dx);
                let mut info = [0u8; 34];
                info[0..2].copy_from_slice(&1u16.to_le_bytes());   // pais 1 (US)
                info[2..4].copy_from_slice(&437u16.to_le_bytes()); // code page
                info[4] = 0;                                       // formato fecha: mm/dd/yy
                info[5..9].copy_from_slice(b"$\0\0\0");            // simbolo moneda
                info[9..11].copy_from_slice(b",\0");               // miles
                info[11..13].copy_from_slice(b".\0");              // decimal
                info[13..15].copy_from_slice(b"/\0");              // fecha
                info[15..17].copy_from_slice(b":\0");              // hora
                info[17] = 0;                                     // formato moneda
                info[18] = 2;                                     // digitos
                info[19] = 0;                                     // formato hora 12h
                info[24..26].copy_from_slice(b",\0");              // separador de datos
                write_mem_abs(addr, &info);
                regs.set_bx(1); ok(regs, 1);
            }
        }
        0x5B => { // CREATE NEW (exclusivo)
            create_handle(regs, true);
        }
        0x5C => { // LOCK/UNLOCK: mono-tarea, se acepta
            if regs.al() > 1 { fail(regs, ERR_FUNC); } else { ok(regs, 0); }
        }
        0x5E => { // MACHINE NAME
            match regs.al() {
                0x00 => {
                    let addr = far_ptr(regs.ds, regs.dx());
                    let nm = unsafe { state().machine_name };
                    write_mem_abs(addr, &nm);
                    regs.set_cx(8); ok(regs, 0);
                }
                0x01 => {
                    let addr = far_ptr(regs.ds, regs.dx());
                    let mut nm = [0u8; 16];
                    for k in 0..16 { nm[k] = unsafe { read_volatile((addr + k) as *const u8) }; }
                    unsafe { state().machine_name = nm; }
                    ok(regs, 0);
                }
                _ => fail(regs, ERR_FUNC),
            }
         }
        0x67 => { ok(regs, 0); } // SET HANDLE COUNT (aceptado)
        0x6A => { ok(regs, 0); } // COMMIT FILE (escrituras inmediatas)
        0x32 => { // GET DPB
            let bpb = unsafe { *fat().bpb() };
            let mut dpb = [0u8; 0x21];
            dpb[0] = 2; // unidad C:
            dpb[1] = 0;
            dpb[2..4].copy_from_slice(&bpb.bytes_per_sector.to_le_bytes());
            dpb[4] = bpb.sectors_per_cluster.saturating_sub(1);
            let mut shift = 0u8; let mut n = bpb.sectors_per_cluster;
            while n > 1 { n >>= 1; shift += 1; }
            dpb[5] = shift;
            dpb[6..8].copy_from_slice(&bpb.reserved_sectors.to_le_bytes());
            dpb[8] = bpb.num_fats;
            dpb[9..11].copy_from_slice(&bpb.root_entry_count.to_le_bytes());
            dpb[11..13].copy_from_slice(&(bpb.first_data_sector as u16).to_le_bytes());
            dpb[13..15].copy_from_slice(&((bpb.cluster_count + 2) as u16).to_le_bytes());
            dpb[15..17].copy_from_slice(&(bpb.fat_size_sectors as u16).to_le_bytes());
            dpb[17..19].copy_from_slice(&0u16.to_le_bytes()); // primer sector dir
            dpb[19..21].copy_from_slice(&0u16.to_le_bytes()); // segmento dir
            dpb[21] = 0xF8; // media descriptor
            dpb[22] = 0xFF;
            dpb[23..27].copy_from_slice(&0xFFFF_FFFFu32.to_le_bytes()); // siguiente DPB: fin
            if crate::dos::emu86::session_active() {
                crate::dos::emu86::poke_linear((crate::dos::emu86::SCRATCH_SEG as usize) << 4, &dpb);
                regs.ds = crate::dos::emu86::SCRATCH_SEG as u64;
                regs.set_bx(0);
            } else {
                let mut seg = 0u64; let mut off = 0u16; encode_far(core::ptr::addr_of!(DPB_BUF) as usize, &mut seg, &mut off); regs.ds = seg; regs.set_bx(off);
            }
            ok(regs, 0);
        }
        0x52 => { // LIST OF LISTS
            let mut lol = [0u8; 0x30];
            if crate::dos::emu86::session_active() {
                // DPB en 0060:0000, LoL en 0060:0040
                lol[0..2].copy_from_slice(&0u16.to_le_bytes());
                lol[2..4].copy_from_slice(&crate::dos::emu86::SCRATCH_SEG.to_le_bytes());
                crate::dos::emu86::poke_linear(((crate::dos::emu86::SCRATCH_SEG as usize) << 4) + 0x40, &lol);
                regs.ds = crate::dos::emu86::SCRATCH_SEG as u64;
                regs.set_bx(0x40);
            } else {
                let mut seg = 0u64; let mut off = 0u16; encode_far(core::ptr::addr_of!(LOL_BUF) as usize, &mut seg, &mut off); regs.ds = seg; regs.set_bx(off);
            }
            ok(regs, 0);
        }
        0x5A => { // CREATE TEMP FILE
            let (raw, len) = read_cstr(regs.ds, regs.dx(), 0);
            let mut sep = 0usize;
            for i in 0..len { if raw[i] == b'\\' { sep = i + 1; } }
            let prefix = &raw[..sep];
            let tmpl = &raw[sep..len];
            let mut made: Option<(u8, [u8; 11], [u8; 13], usize)> = None;
            for k in 0u16..16 {
                let hex = [b"0123456789ABCDEF"[((k >> 4) & 0xF) as usize], b"0123456789ABCDEF"[(k & 0xF) as usize]];
                let mut comp = [0u8; 13];
                let cl = core::cmp::min(tmpl.len(), 12);
                comp[..cl].copy_from_slice(&tmpl[..cl]);
                if cl >= 2 { comp[cl - 2] = hex[0]; comp[cl - 1] = hex[1]; }
                let n83 = to_name83(&comp[..cl]);
                let parent = unsafe { state().cwd };
                if unsafe { find_in_dir(fat(), parent, &comp[..cl]) }.is_some() { continue; }
                if let Ok(e) = with_fat(|f| f.create_file(parent, n83, ATTR_ARCHIVE)) {
                    made = Some((k as u8, n83, comp, cl));
                    let _ = e;
                    break;
                }
            }
            match made {
                Some((_k, _n83, comp, cl)) => {
                    // reescribir el nombre generado en el buffer del llamante
                    let addr = far_ptr(regs.ds, regs.dx());
                    write_mem_abs(addr, prefix);
                    write_mem_abs(addr + sep, &comp[..cl]);
                    write_mem_abs(addr + sep + cl, &[0u8]);
                    let parent = unsafe { state().cwd };
                    let entry = unsafe { find_in_dir(fat(), parent, &comp[..cl]) };
                    match entry {
                        Some(e) => match alloc_handle(unsafe { state() }, e, 2) { Ok(h) => ok(regs, h as u16), Err(e2) => fail(regs, e2) },
                        None => fail(regs, ERR_FILE),
                    }
                }
                None => fail(regs, 0x50), // ya existen todos
            }
        }
        0x69 => { // GET/SET SERIAL NUMBER
            let drive = (regs.bx() & 0xFF) as u8;
            if drive != 0 && drive != 3 { fail(regs, ERR_INVALID_DRIVE); }
            else if regs.al() == 0 { regs.set_bx(0x1234); regs.set_cx(0x5678); ok(regs, 0); }
            else if regs.al() == 1 { ok(regs, 0); } // set: aceptado
            else { fail(regs, ERR_FUNC); }
        }
        0x18 => { regs.set_al(0); } // NUL
        0x1D | 0x1E | 0x1F | 0x20 => { regs.set_al(0); } // parametros de dispositivo FCB
        0x5D => { // SERVER CALL / SDA
            match regs.al() {
                0x06 => { // direccion del Swappable Data Area
                    if crate::dos::emu86::session_active() {
                        regs.ds = crate::dos::emu86::SCRATCH_SEG as u64;
                        regs.rsi = 0x80;
                    } else { regs.ds = 0; regs.rsi = 0; }
                    ok(regs, 0);
                }
                _ => { ok(regs, 0); } // resto: aceptado (sin red)
            }
        }
        0x63 => { // DBCS (tabla de lead bytes: SBCS = vacia)
            if regs.al() == 0 {
                if crate::dos::emu86::session_active() {
                    crate::dos::emu86::poke_linear(((crate::dos::emu86::SCRATCH_SEG as usize) << 4) + 0xC0, &[0u8]);
                    regs.ds = crate::dos::emu86::SCRATCH_SEG as u64;
                    regs.rsi = 0xC0;
                } else { regs.ds = 0; regs.rsi = 0; }
                ok(regs, 0);
            } else { ok(regs, 0); } // set: aceptado
        }
        0x65 => { // EXTENDED COUNTRY INFO
            let addr = far_ptr(regs.ds, regs.dx());
            let mut info = [0u8; 0x26];
            info[0..2].copy_from_slice(&0x24u16.to_le_bytes()); // longitud siguiente
            info[2..4].copy_from_slice(&1u16.to_le_bytes());    // pais
            info[4..6].copy_from_slice(&437u16.to_le_bytes());  // code page
            write_mem_abs(addr, &info);
            ok(regs, 0);
        }
        0x66 => { // GLOBAL CODE PAGE
            match regs.al() {
                1 => { regs.set_bx(437); regs.set_dx(437); ok(regs, 0); }
                2 => { ok(regs, 0); } // set: aceptado
                _ => fail(regs, ERR_FUNC),
            }
        }
        0x8F => { // GET COUNTRY (via AL)
            let addr = far_ptr(regs.ds, regs.dx());
            let mut info = [0u8; 34];
            info[0..2].copy_from_slice(&1u16.to_le_bytes());
            info[2..4].copy_from_slice(&437u16.to_le_bytes());
            info[13..15].copy_from_slice(b"/\0");
            info[15..17].copy_from_slice(b":\0");
            write_mem_abs(addr, &info);
            regs.set_bx(1); ok(regs, 1);
        }
        0x5F => fail(regs, 0x53), // redireccionador de red no instalado
        0x64 | 0x6B | 0x80 | 0x81 | 0x82 => fail(regs, ERR_FUNC),
        0xA0..=0xAA | 0xFA..=0xFF => fail(regs, 0x53), // red no instalada
        0x47 => {
            // GET CWD (DL=drive, DS:SI=64-byte buffer)
            let s = unsafe { state() };
            let mut buf=[0u8;64];
            if s.cwd.is_none() { buf[0]=0; }
            else {
                let n = core::cmp::min(s.cwd_name_len, 62);
                buf[..n].copy_from_slice(&s.cwd_name[..n]);
                buf[n]=0;
            }
            let base = ((regs.ds as usize) << 4) + (regs.si() as usize);
            write_mem_abs(base, &buf);
            ok(regs, 0x0100);
        }
        0x3C => { // CREAT / TRUNCATE
            create_handle(regs, false);
        }
        0x3D => {
            // OPEN
            let s = unsafe { state() };
            let r = match resolve_path(unsafe { fat() }, s, regs.ds, regs.dx(), false) {
                Ok(v) => v,
                Err(e) => {
                    fail(regs, e);
                    return;
                }
            };
            let entry = match r.entry {
                Some(e) if !e.is_dir() => e,
                _ => {
                    fail(regs, ERR_FILE);
                    return;
                }
            };
            match alloc_handle(unsafe { state() }, entry, regs.al()) {
                Ok(h) => ok(regs, h as u16),
                Err(e) => fail(regs, e),
            }
        }
        0x3E => {
            // CLOSE
            let idx = regs.bx() as usize;
            if idx >= MAX_HANDLES || unsafe { state().handles[idx] }.is_none() {
                fail(regs, ERR_ACCESS);
                return;
            }
            unsafe { state().handles[idx] = None };
            ok(regs, 0);
        }
        0x3F => {
            // READ
            let idx = regs.bx() as usize;
            if idx >= MAX_HANDLES {
                fail(regs, ERR_ACCESS);
                return;
            }
            let mut h = match unsafe { state().handles[idx] } {
                Some(h) => h,
                None => {
                    fail(regs, ERR_ACCESS);
                    return;
                }
            };
            let mut chunk = [0u8; 512];
            let mut remaining = regs.cx();
            let mut dst = regs.dx();
            let mut total = 0u16;
            while remaining > 0 {
                let want = min(remaining as usize, chunk.len()) as u16;
                let n = match with_fat(|f| f.read_file(&h.entry, h.pos, &mut chunk[..want as usize])) {
                    Ok(n) => n as u16,
                    Err(e) => {
                        fail(regs, e);
                        return;
                    }
                };
                if n == 0 {
                    break;
                }
                write_mem(regs.ds, dst, &chunk[..n as usize]);
                h.pos += n as u32;
                dst = dst.wrapping_add(n);
                total += n;
                remaining -= n;
            }
            unsafe { state().handles[idx] = Some(h) };
            ok(regs, total);
        }
        0x40 => {
            // WRITE
            let idx = regs.bx() as usize;
            if idx >= MAX_HANDLES {
                fail(regs, ERR_ACCESS);
                return;
            }
            let mut h = match unsafe { state().handles[idx] } {
                Some(h) => h,
                None => {
                    fail(regs, ERR_ACCESS);
                    return;
                }
            };
            let mut chunk = [0u8; 512];
            let mut remaining = regs.cx();
            let mut src = regs.dx();
            let mut total = 0u16;
            while remaining > 0 {
                let want = min(remaining as usize, chunk.len()) as u16;
                read_mem(regs.ds, src, &mut chunk[..want as usize]);
                let n = match with_fat(|f| {
                    f.write_file(&mut h.entry, h.pos, &chunk[..want as usize])
                }) {
                    Ok(n) => n as u16,
                    Err(e) => {
                        unsafe { state().handles[idx] = Some(h) };
                        fail(regs, e);
                        return;
                    }
                };
                h.pos += n as u32;
                src = src.wrapping_add(n);
                total += n;
                remaining -= n;
            }
            unsafe { state().handles[idx] = Some(h) };
            ok(regs, total);
        }
        0x41 => {
            // UNLINK
            let s = unsafe { state() };
            let r = match resolve_path(unsafe { fat() }, s, regs.ds, regs.dx(), false) {
                Ok(v) => v,
                Err(e) => {
                    fail(regs, e);
                    return;
                }
            };
            let entry = match r.entry {
                Some(e) if !e.is_dir() => e,
                _ => {
                    fail(regs, ERR_FILE);
                    return;
                }
            };
            match with_fat(|f| f.delete_entry(&entry)) {
                Ok(_) => ok(regs, 0),
                Err(e) => fail(regs, e),
            }
        }
        0x42 => {
            // LSEEK
            let idx = regs.bx() as usize;
            if idx >= MAX_HANDLES {
                fail(regs, ERR_ACCESS);
                return;
            }
            let mut h = match unsafe { state().handles[idx] } {
                Some(h) => h,
                None => {
                    fail(regs, ERR_ACCESS);
                    return;
                }
            };
            let delta = (((regs.cx() as u32) << 16) | regs.dx() as u32) as i32;
            let base = match regs.al() {
                0 => 0i32,
                1 => h.pos as i32,
                2 => h.entry.size as i32,
                _ => {
                    fail(regs, ERR_FUNC);
                    return;
                }
            };
            let new_pos = base.saturating_add(delta).max(0) as u32;
            h.pos = new_pos;
            unsafe { state().handles[idx] = Some(h) };
            regs.rdx = ((new_pos >> 16) & 0xFFFF) as u64;
            ok(regs, new_pos as u16);
        }
        0x43 => {
            // CHATTR / GETATTR
            let s = unsafe { state() };
            let r = match resolve_path(unsafe { fat() }, s, regs.ds, regs.dx(), false) {
                Ok(v) => v,
                Err(e) => {
                    fail(regs, e);
                    return;
                }
            };
            let mut entry = match r.entry {
                Some(e) => e,
                None => {
                    fail(regs, ERR_FILE);
                    return;
                }
            };
            if regs.al() == 1 {
                let attr = regs.cx() as u8;
                match with_fat(|f| f.set_entry_attrs(&mut entry, attr)) {
                    Ok(_) => ok(regs, 0),
                    Err(e) => fail(regs, e),
                }
            } else {
                regs.set_cx(entry.attr as u16);
                ok(regs, entry.attr as u16);
            }
        }
        0x48 => {
            // ALLOC MEMORY
            let s = unsafe { state() };
            let paras = if regs.bx() == 0xFFFF {
                let largest = s.mcb.largest();
                regs.set_bx(largest);
                ok(regs, largest);
                return;
            } else {
                regs.bx()
            };
            match s.mcb.alloc(paras, s.psp_seg) {
                Some(seg) => ok(regs, seg),
                None => fail(regs, ERR_MEMORY),
            }
        }
        0x49 => {
            // FREE MEMORY
            let seg = regs.es();
            if unsafe { state().mcb.free(seg) } {
                ok(regs, 0)
            } else {
                fail(regs, ERR_ACCESS)
            }
        }
        0x4A => {
            // RESIZE MEMORY
            let seg = regs.es();
            if unsafe { state().mcb.resize(seg, regs.bx()) } {
                ok(regs, 0)
            } else {
                fail(regs, ERR_MEMORY)
            }
        }
        0x4D => { // GET RETURN CODE
            let code = unsafe { state().exit_code } as u16;
            regs.set_ax(code); // AH=0 (terminacion normal), AL=codigo
            regs.set_bx(0); regs.set_cx(0); regs.set_dx(0);
        }
        0x4E => {
            // FINDFIRST
            let s = unsafe { state() };
            let r = match resolve_path(unsafe { fat() }, s, regs.ds, regs.dx(), true) {
                Ok(v) => v,
                Err(e) => {
                    fail(regs, e);
                    return;
                }
            };
            let pat_len = min(r.component_len, 128);
            let mut find = FindState::new();
            find.active = true;
            find.dir = r.parent;
            find.pattern[..pat_len].copy_from_slice(&r.path_component()[..pat_len]);
            find.pattern_len = pat_len;
            find.attr_mask = regs.cx() as u8;
            find.index = 0;
            unsafe { state().find = find };
            if regs.cx() as u8 & ATTR_VOLUME_ID != 0 {
                fail(regs, ERR_NO_MORE);
                return;
            }
            let s = unsafe { state() };
            match find_next_entry(s) {
                Ok(entry) => {
                    fill_dta(s, &entry, regs.cx() as u8);
                    ok(regs, 0);
                }
                Err(e) => fail(regs, e),
            }
        }
        0x4F => {
            // FINDNEXT
            if !unsafe { state().find.active } {
                fail(regs, ERR_NO_MORE);
                return;
            }
            let s = unsafe { state() };
            let mask = s.find.attr_mask;
            match find_next_entry(s) {
                Ok(entry) => {
                    fill_dta(s, &entry, mask);
                    ok(regs, 0);
                }
                Err(e) => fail(regs, e),
            }
        }
        0x4B => {
            // EXEC - no soportado en kernel (se usa emu86 desde GUI). Responder limpio.
            fail(regs, ERR_FUNC);
        }
        0x4D => {
            // Get return code of subprogram
            let code = unsafe { state().exit_code as u16 };
            regs.set_ax(code);
            regs.rflags &= !CF;
        }
        0x54 => {
            regs.set_al(if unsafe{VERIFY_FLAG}{1}else{0});
            ok(regs, 0);
        }
        0x56 => {
            // RENAME file (DS:DX old, ES:DI new) - usa nombres en cwd
            let (oldb, oldl) = read_cstr(regs.ds, regs.dx(), 0);
            let (newb, newl) = read_cstr(regs.es, regs.rdi as u16, 0);
            fn bname(b:&[u8], l:usize) -> &[u8] {
                let mut s=0usize; for i in 0..l { if b[i]==b'\\' || b[i]==b'/' || b[i]==b':' { s=i+1; } } &b[s..l]
            }
            match rename_cwd(bname(&oldb, oldl), bname(&newb, newl)) {
                Ok(()) => { regs.set_carry(false); ok(regs, 0); }
                Err(e) => fail(regs, e),
            }
        }
        0x57 => {
            // GET/SET FILE TIME/DATE
            let s = unsafe { state() };
            let time = ((s.clock.hour as u16) << 11) | ((s.clock.minute as u16) << 5) | ((s.clock.second as u16) / 2);
            let date = (((s.date.year.saturating_sub(1980)) as u16) << 9) | ((s.date.month as u16) << 5) | (s.date.day as u16);
            if regs.al() == 0 { regs.set_cx(time); regs.set_dx(date); ok(regs, 0); }
            else { ok(regs, 0); }
        }
        0x58 => {
            // get/set memory allocation strategy (stub)
            if regs.al() == 0 { regs.set_ax(0); ok(regs,0); } else { ok(regs,0); }
        }
        0x60 => { // truename - stub: copiar nombre tal cual
            let (src, slen) = read_cstr(regs.ds, regs.rsi as u16, 0);
            let dst = far_ptr(regs.es, regs.rdi as u16);
            let n = core::cmp::min(slen+1, 128);
            write_mem_abs(dst, &src[..n]);
            regs.set_carry(false); ok(regs, 0);
        }
        0x5F => { regs.set_carry(true); regs.set_ax(ERR_FUNC); } // network redirector not supported
        0x65 => { regs.set_carry(false); regs.set_ax(0); } // ext country info stub
        0x66 => { regs.set_carry(false); regs.set_ax(0x01B5); } // codepage 437
        0x67 => { regs.set_carry(false); ok(regs, 0); } // set handle count
        0x68 => { regs.set_carry(false); ok(regs, 0); } // commit file
        0x6C => { regs.set_carry(true); regs.set_ax(ERR_FUNC); } // extended open/create (not impl)
        0x63 => { regs.set_carry(false); regs.set_al(0); } // DBCS lead byte table stub
        0x71 => { // LFN stubs mínimos (aislado)
            match regs.al() {
                0x39 => { /* mkdir LFN */ regs.rflags &= !CF; ok(regs,0); }
                0x3A => { /* rmdir LFN */ regs.rflags &= !CF; ok(regs,0); }
                0x41 => { /* unlink LFN */ regs.rflags &= !CF; ok(regs,0); }
                0x43 => { /* get/set file attrs LFN */ regs.set_cx(0x20); regs.rflags &= !CF; ok(regs,0); }
                0x47 => { /* get cur dir LFN */ regs.rflags &= !CF; ok(regs,0); }
                0x4E => { /* find first LFN */ fail(regs, ERR_NO_MORE); }
                0x4F => { /* find next LFN */ fail(regs, ERR_NO_MORE); }
                0x60 => { /* truename LFN */ fail(regs, ERR_FUNC); }
                0x6C => { /* extended open/create */ fail(regs, ERR_FUNC); }
                0xA0 => { /* get volume info */ fail(regs, ERR_FUNC); }
                _ => { regs.set_carry(true); regs.set_ax(ERR_FUNC); }
            }
        }
        0x55 => {
            // Create PSP: se devuelve el segmento reservado por el nucleo.
            unsafe { state().psp_seg = 0x1000 };
            ok(regs, 0x1000);
        }
        0x62 => {
            regs.set_bx(unsafe { state().psp_seg });
            ok(regs, 0);
        }
        _ => fail(regs, ERR_FUNC),
    }
}

// ---------------------------------------------------------------------------
// Prueba automatica: servicios reales + comprobacion de resultados
// ---------------------------------------------------------------------------

static PATH_README: &[u8] = b"C:\\README.TXT\0";
static PATH_NEW: &[u8] = b"C:\\INT21.TXT\0";
static PATH_DIR: &[u8] = b"C:\\INT21DIR\0";
static PATH_ROOT: &[u8] = b"C:\\\0";
static WRITE_TEXT: &[u8] = b"INT 21h implementado en Rust - Hito 2\r\n";

static mut DTA_BUFFER: [u8; 128] = [0; 128];
static mut IO_BUFFER: [u8; 256] = [0; 256];

fn dta_addr() -> usize {
    addr_of_mut!(DTA_BUFFER) as usize
}

fn io_addr() -> usize {
    addr_of_mut!(IO_BUFFER) as usize
}

fn set_path(regs: &mut Regs, path: &'static [u8]) {
    set_ptr(regs, path.as_ptr() as usize);
}

fn report(con: &mut Console, good: bool, message: &str) -> bool {
    let _ = writeln!(con, "[{}] {}", if good { "OK" } else { "!!" }, message);
    good
}

/// Ejecuta una bateria de comprobaciones usando `int 0x21` real para los
/// servicios sin punteros y el despachador Rust directo para los que usan
/// DS:DX (en modo largo no se pueden cargar segmentos arbitrarios en DS).
pub fn selftest() {
    let con = unsafe { console() };
    let mut all = true;

    let mut r = Regs::with_ah(0x30);
    raw_int21(&mut r);
    all &= report(
        con,
        r.ax() == 0x0A07 && r.carry() == false,
        "INT 21h real (int 0x21): AH=30h devuelve version 7.1 de FDOS/kernel.",
    );

    let mut r = Regs::with_ah(0x2C);
    raw_int21(&mut r);
    all &= report(
        con,
        r.cx() == 0x0332 && !r.carry(),
        "INT 21h real: AH=2Ch devuelve hora 03:50 del reloj del kernel.",
    );

    let mut r = Regs::with_ah(0x1A);
    set_ptr(&mut r, dta_addr());
    dispatch(&mut r);
    all &= report(con, !r.carry(), "INT 21h/1Ah: DTA instalado en memoria del kernel.");

    let mut r = Regs::with_ah(0x4E);
    set_path(&mut r, PATH_README);
    r.set_cx(0);
    dispatch(&mut r);
    let dta = unsafe { &*core::ptr::addr_of!(DTA_BUFFER) };
    let name_ok = &dta[0x1E..0x1E + 10] == b"README.TXT";
    let size_ok = u32::from_le_bytes([dta[0x1A], dta[0x1B], dta[0x1C], dta[0x1D]]) > 0;
    all &= report(
        con,
        !r.carry() && name_ok && size_ok,
        "INT 21h/4Eh: findfirst localiza README.TXT en el DTA.",
    );

    let mut r = Regs::with_ah(0x3D);
    set_path(&mut r, PATH_README);
    dispatch(&mut r);
    let handle = r.ax();
    let mut r = Regs::with_ah(0x3F);
    r.set_bx(handle);
    r.set_cx(64);
    set_ptr(&mut r, io_addr());
    dispatch(&mut r);
    let n = r.ax() as usize;
    let io = unsafe { &*core::ptr::addr_of!(IO_BUFFER) };
    let read_ok = !r.carry() && n > 0 && io[..n].starts_with(b"L-SYSTEM DOS");
    all &= report(
        con,
        read_ok,
        "INT 21h/3Dh+3Fh: apertura y lectura de README.TXT desde FAT.",
    );
    let mut r = Regs::with_ah(0x3E);
    r.set_bx(handle);
    dispatch(&mut r);
    all &= report(con, !r.carry(), "INT 21h/3Eh: handle cerrado correctamente.");

    let mut r = Regs::with_ah(0x3C);
    set_path(&mut r, PATH_NEW);
    dispatch(&mut r);
    let new_handle = r.ax();
    let created = !r.carry();
    let mut r = Regs::with_ah(0x40);
    r.set_bx(new_handle);
    r.set_cx(WRITE_TEXT.len() as u16);
    set_ptr(&mut r, WRITE_TEXT.as_ptr() as usize);
    dispatch(&mut r);
    let written = r.ax() as usize;
    let mut r = Regs::with_ah(0x3E);
    r.set_bx(new_handle);
    dispatch(&mut r);

    let mut r = Regs::with_ah(0x3D);
    set_path(&mut r, PATH_NEW);
    dispatch(&mut r);
    let verify_handle = r.ax();
    let mut r = Regs::with_ah(0x3F);
    r.set_bx(verify_handle);
    r.set_cx(WRITE_TEXT.len() as u16);
    set_ptr(&mut r, io_addr());
    dispatch(&mut r);
    let n = r.ax() as usize;
    let io = unsafe { &*core::ptr::addr_of!(IO_BUFFER) };
    let roundtrip = n == WRITE_TEXT.len() && &io[..n] == WRITE_TEXT;
    let mut r = Regs::with_ah(0x3E);
    r.set_bx(verify_handle);
    dispatch(&mut r);
    all &= report(
        con,
        created && written == WRITE_TEXT.len() && roundtrip,
        "INT 21h/3Ch+40h+3Fh: C:\\INT21.TXT creado, escrito y leido (39 bytes).",
    );

    let mut r = Regs::with_ah(0x39);
    set_path(&mut r, PATH_DIR);
    dispatch(&mut r);
    // Idempotente: si el directorio ya existe de una ejecucion anterior,
    // 39h devuelve acceso denegado (05h) y eso tambien es valido.
    let mkdir_ok = !r.carry() || r.ax() == ERR_ACCESS;
    let mut r = Regs::with_ah(0x3B);
    set_path(&mut r, PATH_DIR);
    dispatch(&mut r);
    let chdir_ok = !r.carry();
    let mut r = Regs::with_ah(0x3B);
    set_path(&mut r, PATH_ROOT);
    dispatch(&mut r);
    all &= report(
        con,
        mkdir_ok && chdir_ok && !r.carry(),
        "INT 21h/39h+3Bh: mkdir C:\\INT21DIR y navegacion de directorios.",
    );

    let mut r = Regs::with_ah(0x48);
    r.rbx = 16;
    dispatch(&mut r);
    let seg = r.ax();
    let alloc_ok = !r.carry() && seg != 0;
    let mut r = Regs::with_ah(0x4A);
    r.set_bx(8); // nuevo tamano: 8 parrafos
    r.es = seg as u64;
    dispatch(&mut r);
    let resize_ok = !r.carry();
    let mut r = Regs::with_ah(0x49);
    r.es = seg as u64;
    dispatch(&mut r);
    all &= report(
        con,
        alloc_ok && resize_ok && !r.carry(),
        "INT 21h/48h+4Ah+49h: MCB first-fit, resize y free verificados.",
    );

    let set_seg: u16 = 0x1234;
    let set_off: u16 = 0x5678;
    let expected_linear = (set_seg as usize) * 16 + set_off as usize;
    let mut r = Regs::with_ah(0x25);
    r.set_al(0x60);
    r.ds = set_seg as u64;
    r.set_dx(set_off);
    dispatch(&mut r);
    let mut r = Regs::with_ah(0x35);
    r.set_al(0x60);
    dispatch(&mut r);
    // 35h devuelve el puntero en su forma canonica (segmento normalizado),
    // por eso se compara la direccion lineal, no el seg:off original.
    let got_linear = decode_far(r.es, r.bx());
    all &= report(
        con,
        !r.carry() && got_linear == expected_linear,
        "INT 21h/25h+35h: tabla de vectores del kernel leida y escrita.",
    );

    let mut r = Regs::with_ah(0x36);
    dispatch(&mut r);
    all &= report(
        con,
        !r.carry() && r.ax() == 1 && r.cx() == 512,
        "INT 21h/36h: geometria y clusters libres del volumen FAT.",
    );

    // Prueba base emulador 8086 + .COM (Hito 4 base)
    let demo: &[u8] = &[
        0xBA, 0x0C, 0x01,       // mov dx, 0x010C
        0xB4, 0x09,             // mov ah, 09h
        0xCD, 0x21,             // int 21h
        0xB8, 0x00, 0x4C,       // mov ax, 4C00h
        0xCD, 0x21,             // int 21h
        b'H',b'o',b'l',b'a',b' ',b'd',b'e',b's',b'd',b'e',b' ',b'.',b'C',b'O',b'M',
        b' ',b'(',b'e',b'm',b'u',b'8',b'0',b'8',b'6',b')',b' ',b'e',b'n',b' ',
        b'r',b'u',b's',b't',b'-',b'd',b'o',b's',b'!',b'$',0
    ];
    crate::dos::emu86::run_com(demo);
    let _ = writeln!(con, "");

    // Guardar demo como EMU86.COM en FAT y ejecutarla desde disco (no pisa apps reales).
    let mut r = Regs::with_ah(0x3C);
    set_path(&mut r, b"C:\\EMU86.COM\0");
    dispatch(&mut r);
    let com_handle = r.ax();
    let mut com_created = !r.carry();
    if com_created {
        let mut w = Regs::with_ah(0x40);
        w.set_bx(com_handle);
        w.set_cx(demo.len() as u16);
        set_ptr(&mut w, demo.as_ptr() as usize);
        dispatch(&mut w);
        com_created = com_created && !w.carry() && w.ax() as usize == demo.len();
        let mut c = Regs::with_ah(0x3E); c.set_bx(com_handle); dispatch(&mut c);
    }
    // Cargar desde FAT y ejecutar
    let mut r = Regs::with_ah(0x3D);
    set_path(&mut r, b"C:\\EMU86.COM\0");
    dispatch(&mut r);
    let h = r.ax();
    let mut loaded = !r.carry();
    let mut img=[0u8;256];
    let mut nread=0usize;
    if loaded {
        let mut rr = Regs::with_ah(0x3F);
        rr.set_bx(h); rr.set_cx(256); set_ptr(&mut rr, io_addr()); dispatch(&mut rr);
        loaded = loaded && !rr.carry();
        nread = rr.ax() as usize;
        let io = unsafe { &*core::ptr::addr_of!(IO_BUFFER) };
        img[..nread].copy_from_slice(&io[..nread]);
        let mut c = Regs::with_ah(0x3E); c.set_bx(h); dispatch(&mut c);
    }
    let ran = loaded && nread == demo.len();
    if ran { crate::dos::emu86::run_com(&img[..nread]); let _ = writeln!(con, ""); }
    all &= report(con, com_created && ran, "HITO 4 base: emulador 8086 ejecuta .COM (INT 21h AH=09h/4Ch).");

    // INT 13h EDD (AH=42h, LBA/DAP) ejecutado desde emu86
    {
        let edd: &[u8] = &[0xC6, 0x06, 0x00, 0x03, 0x10, 0xC7, 0x06, 0x02, 0x03, 0x01, 0x00, 0xC7, 0x06, 0x04, 0x03, 0x00, 0x04, 0xC7, 0x06, 0x06, 0x03, 0x00, 0x00, 0xC7, 0x06, 0x08, 0x03, 0x00, 0x00, 0xC7, 0x06, 0x0A, 0x03, 0x00, 0x00, 0xBE, 0x00, 0x03, 0xB4, 0x42, 0xB2, 0x80, 0xCD, 0x13, 0x72, 0x1A, 0x80, 0x3E, 0xFE, 0x05, 0x55, 0x75, 0x13, 0x80, 0x3E, 0xFF, 0x05, 0xAA, 0x75, 0x0C, 0xBA, 0x54, 0x01, 0xB4, 0x09, 0xCD, 0x21, 0xB8, 0x00, 0x4C, 0xCD, 0x21, 0xBA, 0x5B, 0x01, 0xB4, 0x09, 0xCD, 0x21, 0xB8, 0x01, 0x4C, 0xCD, 0x21, 0x45, 0x44, 0x44, 0x5F, 0x4F, 0x4B, 0x24, 0x45, 0x44, 0x44, 0x5F, 0x45, 0x52, 0x52, 0x24];
        crate::dos::gui_capture_start();
        crate::dos::emu86::run_com(edd);
        let mut cap = [0u8; 2048];
        let en = crate::dos::gui_capture_take(&mut cap);
        let ok_edd = cap[..en].windows(6).any(|w| w == b"EDD_OK");
        all &= report(con, ok_edd, "INT 13h/42h: lectura LBA con DAP (EDD) desde emu86.");
    }

    // Prueba opcional: READNTFS.EXE si existe en la FAT (solo detectar; ejecución manual desde GUI/terminal).
    let mut r = Regs::with_ah(0x3D);
    set_path(&mut r, b"C:\\READNTFS.EXE\0");
    dispatch(&mut r);
    if !r.carry() {
        let hh = r.ax();
        let mut cc = Regs::with_ah(0x3E); cc.set_bx(hh); dispatch(&mut cc);
        let _ = writeln!(con, "[INFO] READNTFS.EXE encontrado en FAT (listo para ejecutar desde terminal/GUI).");
    } else {
        let _ = writeln!(con, "[INFO] READNTFS.EXE no encontrado (prueba opcional omitida).");
    }

    let _ = writeln!(con, "");
    if all {
        let _ = writeln!(
            con,
            "HITO 2 COMPLETADO. INT 21h en Rust + FAT con handles/MCB operativos."
        );
    } else {
        let _ = writeln!(con, "[!!] HITO 2 incompleto: revisa las comprobaciones anteriores.");
    }
}
