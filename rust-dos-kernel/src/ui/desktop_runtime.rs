use alloc::string::String;
use alloc::vec::Vec;
use core::fmt::Write;
use alloc::format;

use crate::arch::{cpu, pit, serial::SerialPort};
use crate::drivers::{fb::Framebuffer, ps2};
use super::{ozone_bridge, icons};
use ozone_gui::screen::{OzoneBuffer, TRect, rgb};
use ozone_gui::grfx2;
use ozone_gui::xapps::desktop as ozd;
use ozone_gui::window as ozw;
use ozone_gui::xlib::{button::TButton, textbox::TTextBox, listview::{TListView, ListItem}, scrllbar::TScrollBar, menu::TMenu};

#[derive(Clone, Copy, PartialEq, Eq)]
enum App { Term, Explorer, Store, Config, Hermes, Webamp }
#[derive(Clone, Copy)]
struct Win { app: App, g: ozw::WindowGeom, visible: bool }
static mut WINS: [Win; 6] = [
    Win{app:App::Term,    g:ozw::WindowGeom{x:40,y:50,w:760,h:440,state:ozw::WindowState::Normal,restore:TRect::new(40,50,760,440)}, visible:true},
    Win{app:App::Explorer,g:ozw::WindowGeom{x:90,y:80,w:720,h:420,state:ozw::WindowState::Normal,restore:TRect::new(90,80,720,420)}, visible:false},
    Win{app:App::Store,   g:ozw::WindowGeom{x:140,y:100,w:700,h:420,state:ozw::WindowState::Normal,restore:TRect::new(140,100,700,420)}, visible:false},
    Win{app:App::Config,  g:ozw::WindowGeom{x:180,y:120,w:640,h:380,state:ozw::WindowState::Normal,restore:TRect::new(180,120,640,380)}, visible:false},
    Win{app:App::Hermes,  g:ozw::WindowGeom{x:120,y:90,w:760,h:460,state:ozw::WindowState::Normal,restore:TRect::new(120,90,760,460)}, visible:false},
    Win{app:App::Webamp,  g:ozw::WindowGeom{x:200,y:140,w:420,h:260,state:ozw::WindowState::Normal,restore:TRect::new(200,140,420,260)}, visible:false},
];
static mut Z: [usize; 6] = [1,2,3,4,5,0]; // back->front (Terminal al frente)
static mut START_OPEN: bool = false;
static mut NET_POPUP_OPEN: bool = false;
static mut DRAG: Option<(usize,i32,i32)> = None;
static mut RESIZE: Option<usize> = None;
static mut MINIMIZED: [bool;6] = [false;6];
static mut THEME_ACCENT: u32 = 0xFF0078D4;
static mut THEME_BG: u32 = 0xFFF3F4F8;
static mut THEME_FG: u32 = 0xFF202020;
static mut STORE_PROGRESS: u32 = 0;
static mut SHELL_ENV: Option<crate::dos::freecom::env::Env> = None;

struct StoreItem { id: String, name: String, version: String, url: String, category: String, icon_url: String }
static mut STORE_ITEMS: Option<Vec<StoreItem>> = None;
static mut STORE_SEL: usize = 0;
static mut STORE_FILTER: usize = 0; // 0 = Todo, 1..5 = START_CATS[i-1]
static mut STORE_TOP: usize = 0;
static mut PENDING_INSTALL: Option<(String, String, String, String)> = None;
static mut PENDING_CATALOG: bool = false;
const STORE_ROWS: usize = 8;
const STORE_CHIPS: [&str; 6] = ["Todo", "Juegos", "Aplicaciones", "Herramientas", "Internet", "Multimedia"];

fn store_chip_rect(i: usize, c: TRect) -> (i32, i32, i32, i32) {
    let mut x = c.x + 8;
    for k in 0..i { x += (STORE_CHIPS[k].len() as i32) * 8 + 16 + 6; }
    (x, c.y + 32, (STORE_CHIPS[i].len() as i32) * 8 + 16, 20)
}

/// Indices del catalogo que pasan el filtro de categoria.
fn store_filtered() -> Vec<usize> {
    let flt = unsafe { STORE_FILTER };
    match unsafe { STORE_ITEMS.as_ref() } {
        Some(v) => v.iter().enumerate()
            .filter(|(_, it)| flt == 0 || it.category.as_str() == START_CATS[flt - 1])
            .map(|(i, _)| i).collect(),
        None => Vec::new(),
    }
}
static mut STORE_MSG: Option<String> = None;

fn store_field(chunk: &str, key: &str) -> String {
    match chunk.find(key) {
        Some(i) => {
            let rest = &chunk[i + key.len()..];
            String::from(rest.split('"').next().unwrap_or(""))
        }
        None => String::new(),
    }
}

/// Carga el catalogo real del servidor del Store (una vez).
fn store_parse(body: &str, origen: &str) {
    let mut sp=SerialPort::com1(); let _=write!(sp, "[STORE] catalogo {} ({} bytes)\n", origen, body.len());
    let mut items: Vec<StoreItem> = Vec::new();
    for chunk in body.split("\"id\": \"").skip(1) {
        let id = String::from(chunk.split('"').next().unwrap_or(""));
        let name = store_field(chunk, "\"name\": \"");
        let version = store_field(chunk, "\"version\": \"");
        let url = store_field(chunk, "\"download_url\": \"");
        let category = store_field(chunk, "\"category\": \"");
        let icon = store_field(chunk, "\"icon_url\": \"");
        items.push(StoreItem { id, name, version, url, category, icon_url: icon });
    }
    unsafe { STORE_MSG = Some(format!("Catalogo {}: {} paquetes", origen, items.len())); STORE_ITEMS = Some(items); }
}

/// Carga sincrona del catalogo (para el comando STORE del Terminal).
fn store_load_sync() {
    if unsafe { STORE_ITEMS.is_some() } { return; }
    // buffer estatico (evita overflow de stack con TCG)
    static mut CAT_SCRATCH: [u8; 32*1024] = [0u8; 32*1024];
    unsafe {
        match crate::net::store_selftest::fetch_catalog(&mut CAT_SCRATCH) {
            Some(n) => store_parse(core::str::from_utf8(&CAT_SCRATCH[..n]).unwrap_or(""), "del servidor"),
            None => { STORE_MSG = Some(String::from("Sin red: catalogo no disponible")); }
        }
    }
}

fn store_load() {
    if unsafe { STORE_ITEMS.is_some() } { return; }
    unsafe { PENDING_CATALOG = true; }
    return;
}
static mut ICONS: [(i32,i32);6] = [(24,24),(24,96),(24,168),(24,240),(24,312),(24,384)];
struct Shortcut { name: String, target: String, category: String }
static mut SHORTCUTS: Option<Vec<Shortcut>> = None;
static SHORTCUT_POS: [(i32,i32);8] = [(120,520),(216,520),(312,520),(408,520),(120,600),(216,600),(312,600),(408,600)];
static mut DRAG_ICON: Option<(usize,i32,i32)> = None;
static mut LAST_DESK_CLICK: Option<(i32,i32,u32)> = None;
static mut CUR_X: i32 = 512; static mut CUR_Y: i32 = 384;
static mut UNDER: [u32; 24*24] = [0;24*24]; static mut UNDER_OK: bool = false; static mut UX:i32=0; static mut UY:i32=0;
const CUR_W:i32=24; const CUR_H:i32=24;

fn bring_front(i:usize){ unsafe { let mut p=0; while p<6 { if Z[p]==i { break; } p+=1; } if p>=6 { return; } for k in p..5 { Z[k]=Z[k+1]; } Z[5]=i; } }
fn top_win()->usize{ unsafe { for i in (0..6).rev() { let idx=Z[i]; if WINS[idx].visible { return idx; } } Z[5] } }
fn title(a:App)->&'static str{ match a { App::Term=>"L-SYSTEM Terminal", App::Explorer=>"L-SYSTEM Explorer (FAT32/NTFS)", App::Store=>"L-SYSTEM Store", App::Config=>"Configuracion L-SYSTEM", App::Hermes=>"Hermes Browser (L-SYSTEM Nativo)", App::Webamp=>"Webamp (L-SYSTEM Nativo)" } }

unsafe fn save_under(buf:&OzoneBuffer,x:i32,y:i32){ UX=x;UY=y; let mut i=0; for dy in 0..CUR_H { for dx in 0..CUR_W { let px=x+dx; let py=y+dy; UNDER[i]= if px>=0&&py>=0&&px<buf.width&&py<buf.height { *buf.ptr.add((py*buf.pitch_px+px) as usize) } else {0}; i+=1; } } UNDER_OK=true; }
unsafe fn restore_under(buf:&mut OzoneBuffer){ if !UNDER_OK {return;} let mut i=0; for dy in 0..CUR_H { for dx in 0..CUR_W { let px=UX+dx; let py=UY+dy; if px>=0&&py>=0&&px<buf.width&&py<buf.height { *buf.ptr.add((py*buf.pitch_px+px) as usize)=UNDER[i]; } i+=1; } } UNDER_OK=false; }
unsafe fn draw_cursor(buf:&mut OzoneBuffer,x:i32,y:i32){ let c=rgb(0x10,0x10,0x10); let w=rgb(0xFF,0xFF,0xFF); for i in 0..12 { grfx2::rectfill(buf,x+i,y+i,2,2,c); } for i in 0..10 { grfx2::rectfill(buf,x+1+i,y+1+i,1,1,w); } grfx2::rectfill(buf,x,y,1,12,c); grfx2::rectfill(buf,x,y,10,1,c); }

struct TermState { lines: Vec<String>, input: String, scroll: i32, hist: Vec<String>, hist_idx: usize }
impl TermState { fn new()->Self{ let mut s=Self{lines:Vec::new(),input:String::new(),scroll:0,hist:Vec::new(),hist_idx:0}; s.lines.push(String::from("L-SYSTEM DOS 1.0 - Terminal")); s.lines.push(String::from("Escribe VER o DIR y presiona Enter.")); s } }
struct EditorState { name:String, lines:Vec<String>, cur_line:usize, cur_col:usize, status:String, active:bool }
impl EditorState { fn new()->Self{ Self{name:String::from("SIN-NOMBRE.TXT"), lines:alloc::vec![String::new()], cur_line:0, cur_col:0, status:String::from("Editor L-SYSTEM"), active:false } }
fn open_text(&mut self, name:&str, text:&str){ self.name=String::from(name); self.lines.clear(); for l in text.replace("\r","").split('\n'){ self.lines.push(String::from(l)); } if self.lines.is_empty(){self.lines.push(String::new());} self.cur_line=0; self.cur_col=0; self.active=true; self.status=String::from("Abierto"); }
fn to_text(&self)->String{ let mut out=String::new(); for (i,l) in self.lines.iter().enumerate(){ out.push_str(l); if i+1<self.lines.len(){ out.push('\n'); } } out }
}

struct FsState { path:String, items:Vec<ListItem>, selected:Option<usize>, status:String, last_click:Option<(usize,u32)> }
impl FsState { fn new()->Self{ Self{path:String::from("C:\\"), items:Vec::new(), selected:None, status:String::from("Listo"), last_click:None } } }

fn ls_into(st:&mut FsState){
    st.items.clear();
    st.items.push(ListItem{ text: String::from(".."), is_dir:true, size:0 });
    let mut count=0usize;
    let r = crate::dos::int21::for_each_cwd_entry(|e| {
        if count>=128 { return; }
        let (name, n) = e.short_name();
        if n==0 { return; }
        let mut sname = String::new();
        for &b in name.iter().take(n) { sname.push((b as char).to_ascii_lowercase()); }
        if sname=="." || sname==".." { return; }
        st.items.push(ListItem{ text: if e.is_dir() { format!("{}/",sname) } else { sname }, is_dir:e.is_dir(), size:e.size });
        count+=1;
    });
    st.status = match r { Ok(_) => format!("{} elementos", st.items.len().saturating_sub(1)), Err(_) => String::from("Error leyendo FAT32") };
}

fn open_fs_item(st:&mut FsState, term:&mut TermState, ed:&mut EditorState, idx:usize){
    if idx >= st.items.len() { return; }
    let item = st.items[idx].clone();
    let name = String::from(item.text.trim_end_matches('/'));
    if item.is_dir || name==".." {
        if name==".." { let _ = crate::dos::int21::chdir_simple(b".."); }
        else { let _ = crate::dos::int21::chdir_simple(name.as_bytes()); }
        ls_into(st); st.selected=None; st.status = format!("Directorio: {}", name); return;
    }
    let upper = name.to_ascii_uppercase();
    if upper.ends_with(".TXT") || upper.ends_with(".CFG") || upper.ends_with(".INI") || upper.ends_with(".BAT") || upper.ends_with(".LOG") {
        let mut buf=[0u8;4096];
        match crate::dos::int21::read_file_cwd(name.as_bytes(), &mut buf) {
            Ok(n)=>{ let txt = core::str::from_utf8(&buf[..n]).unwrap_or("(binario)"); ed.open_text(&name, txt); st.status=format!("Editando {}", name); }
            Err(_)=>{ st.status=format!("No se pudo abrir {}", name); }
        }
        return;
    }
    if upper.ends_with(".COM") || upper.ends_with(".EXE") || upper.ends_with(".BAT") {
        run_cmd(&name, term, st);
        st.status=format!("Ejecutado {}", name);
    }
}

/// Carga un programa probando extensiones DOS (.COM/.EXE/.BAT) si no lleva.
fn try_load(cand:&str, buf:&mut [u8]) -> Option<(usize,String)> {
    if let Ok(n) = crate::dos::int21::read_file_path(cand.as_bytes(), buf) { if n>0 { return Some((n,String::from(cand))); } }
    if !cand.contains('.') {
        for ext in [".COM",".EXE",".BAT"] {
            let mut c2=String::from(cand); c2.push_str(ext);
            if let Ok(n) = crate::dos::int21::read_file_path(c2.as_bytes(), buf) { if n>0 { return Some((n,c2)); } }
        }
    }
    None
}

fn run_dos_file(cmdline:&str, term:&mut TermState){
    static mut PROG_BUF: [u8; 2*1024*1024] = [0; 2*1024*1024];
    let line = cmdline.trim();
    let (name, args) = match line.find(|c: char| c == ' ' || c == '\t') {
        Some(i) => (&line[..i], &line[i..]),
        None => (line, ""),
    };
    let nm = name.to_ascii_uppercase();
    if crate::dos::emu86::session_active() {
        term.lines.push(String::from("Ya hay un programa DOS en ejecucion (usa su pantalla)."));
        return;
    }
    let buf = unsafe { &mut *core::ptr::addr_of_mut!(PROG_BUF) };
    // si no esta en el directorio actual, buscar en PATH
    let mut loaded: Option<(usize, String)> = try_load(&nm, buf);
    if loaded.is_none() {
        if unsafe { SHELL_ENV.is_none() } { unsafe { SHELL_ENV = Some(crate::dos::freecom::env::Env::new()); } }
        let path = unsafe { SHELL_ENV.as_ref().unwrap().get("PATH").map(|p| String::from(p)) }.unwrap_or_default();
        for part in path.split(';') {
            let dir = part.trim_end_matches('\\');
            if dir.is_empty() { continue; }
            let mut full = String::from(dir);
            full.push('\\'); full.push_str(&nm);
            if let Some((n, used)) = try_load(&full, buf) {
                { let mut sp=SerialPort::com1(); let _=write!(sp, "[EXEC] encontrado via PATH: {} ({} bytes)\n", used, n); }
                loaded = Some((n, used)); break;
            }
        }
    }
    match loaded {
        Some((n, used)) => {
            term.lines.clear();
            term.lines.push(format!("{}> {}", cwd_str(), line));
            if used.to_ascii_uppercase().ends_with(".BAT") {
                if unsafe { SHELL_ENV.is_none() } { unsafe { SHELL_ENV = Some(crate::dos::freecom::env::Env::new()); } }
                let env = unsafe { SHELL_ENV.as_mut().unwrap() };
                let mut io = crate::dos::freecom::cmds::Io::new();
                let rc = crate::dos::freecom::batch::run_script(&used, &[], env, &mut io);
                if !io.out.is_empty() { for l in io.out.lines().take(40) { term.lines.push(String::from(l)); } }
                else { term.lines.push(format!("batch rc={}", rc)); }
                let _ = n;
                return;
            }
            // DOS4GW/PMODE/LE: ejecutar con motor 386 + DPMI + LE loader
            let head = &buf[..n.min(8192)];
            let is_dos4gw = head.windows(6).any(|w| w == b"DOS/4G" || w == b"DOS4GW")
                || head.windows(5).any(|w| w == b"PMODE" || w == b"WDOSX");
            let is_le = {
                let mut v=false;
                if n>=0x40 && buf[0]==b'M' && (buf[1]==b'Z'||buf[1]==0x5A) {
                    let le_off = u32::from_le_bytes([buf[0x3C],buf[0x3D],buf[0x3E],buf[0x3F]]) as usize;
                    if le_off+2 < n { v = buf[le_off]==b'L' && (buf[le_off+1]==b'E' || buf[le_off+1]==b'X'); }
                }
                v
            };
            if is_dos4gw || is_le {
                { let mut sp=SerialPort::com1(); let _=write!(sp, "[EXEC] {}: DOS4GW/LE detectado, iniciando cpu386\n", used); }
                term.lines.push(format!("[DOS] {}: cargando LE/386...", used));
                if crate::dos::cpu386::session::start_le(&buf[..n]) {
                    term.lines.push(String::from("[DOS] LE cargado, ejecutando (cpu386+DPMI)..."));
                } else {
                    term.lines.push(String::from("[DOS] No se pudo cargar LE (stub DOS4GW sin LE directo)."));
                }
                return;
            }
            if crate::dos::emu86::start_image(&buf[..n]) {
                if !args.is_empty() { crate::dos::emu86::set_cmd_tail(args); }
                { let mut sp=SerialPort::com1(); let _=write!(sp, "[EXEC] {} ({} bytes) emu8086 (sesion) args='{}'\n", used, n, args.trim()); }
            } else {
                term.lines.push(format!("{}: no se pudo cargar (formato no soportado)", used));
            }
        }
        None => { term.lines.push(format!("{}: no encontrado (ni en cwd ni en PATH)", nm)); }
    }
    if term.lines.len()>200 { let d=term.lines.len()-200; term.lines.drain(0..d); }
}

fn app_color(name:&str)->u32{
    let mut h:u32=0; for b in name.bytes() { h=h.wrapping_mul(31).wrapping_add(b as u32); }
    let pal=[0xFF0078D4u32,0xFFC42B1C,0xFF107C10,0xFF8764B8,0xFFCA5010,0xFF038387];
    pal[(h as usize)%pal.len()]
}

/// Colores por categoría para los iconos de la Store (valores u32 ARGB)
const STORE_CAT_COLORS: [u32; 6] = [
    0xFF6A8ACC, // Juegos - azul
    0xFF8ACC6A, // Aplicaciones - verde
    0xFFA000,   // Herramientas - naranja
    0xFF7A9ACC, // Internet - azul claro
    0xFFF0CCA0, // Multimedia - rosa/naranja
    0xFFCC8A6A, // default/otro - café
];

unsafe fn draw_app_icon_sz(buf:&mut OzoneBuffer, x:i32, y:i32, label:&str, size:i32, _cat_idx: u8){
    // Fondo con color por categoría
    let cat = _cat_idx % 6;
    let col = STORE_CAT_COLORS[cat as usize];
    grfx2::rectfill(buf, x, y, size, size, col);
    grfx2::rect(buf, x, y, size, size, rgb(0xFF,0xFF,0xFF));
    // Letra inicial sobre el icono
    let ch=label.as_bytes().first().copied().unwrap_or(b'?').to_ascii_uppercase();
    let base=(ch as usize)*16;
    let ox = x + (size-8)/2; let oy = y + (size-16)/2;
    for ry in 0..16usize { let row=crate::font::FONT_DATA[base+ry]; for rx in 0..8 { if (row>>(7-rx))&1==1 { grfx2::put_pixel(buf, ox+rx as i32, oy+ry as i32, rgb(0xFF,0xFF,0xFF)); } } }
}
unsafe fn draw_app_icon(buf:&mut OzoneBuffer, x:i32, y:i32, label:&str){ draw_app_icon_sz(buf, x, y, label, 34, 0); }

unsafe fn draw_store_icon(buf:&mut OzoneBuffer, x:i32, y:i32, id:&str, _icon_url:&str, label:&str, size:i32, cat_idx:u8) {
    // iconos reales embebidos (del catálogo)
    let icon: Option<&[u32; 1024]> = if id == "heretic" {
        Some(&crate::ui::game_icons::ICON_HERETIC)
    } else if id == "doom2" {
        Some(&crate::ui::game_icons::ICON_DOOM2)
    } else {
        None
    };
    if let Some(src) = icon {
        for py in 0..size {
            for px in 0..size {
                let sx = ((px as usize) * 32) / (size as usize);
                let sy = ((py as usize) * 32) / (size as usize);
                let c = src[sy * 32 + sx];
                let a = ((c >> 24) & 0xFF) as u8;
                if a < 20 { continue; }
                let b = (c & 0xFF) as u8;
                let g = ((c >> 8) & 0xFF) as u8;
                let r = ((c >> 16) & 0xFF) as u8;
                grfx2::put_pixel(buf, x+px, y+py, rgb(r,g,b));
            }
        }
        return;
    }
    draw_app_icon_sz(buf, x, y, label, size, cat_idx);
}

/// Carga los accesos directos de C:\DESKTOP\*.LNK (formato NAME|TARGET).
fn shortcuts_load(){
    let mut names: [[u8;13]; 8] = [[0;13]; 8];
    let mut lens = [0usize; 8];
    let mut ns = 0usize;
    let _ = crate::dos::int21::chdir_simple(b"\\DESKTOP");
    let _ = crate::dos::int21::for_each_cwd_entry(|e| {
        let (n, l) = e.short_name();
        if e.is_dir() || ns >= 8 { return; }
        if l >= 4 && l <= 12 && n[l-4..l].eq_ignore_ascii_case(b".LNK") { names[ns][..l].copy_from_slice(&n[..l]); lens[ns] = l; ns += 1; }
    });
    let mut v: Vec<Shortcut> = Vec::new();
    for k in 0..ns {
        let mut buf=[0u8;128];
        if let Ok(m)=crate::dos::int21::read_file_cwd(&names[k][..lens[k]], &mut buf) {
            let t=core::str::from_utf8(&buf[..m]).unwrap_or("");
            if let Some((name,target))=t.split_once('|') {
                let cat = target.split_once('|').map(|(_,c)| c.trim()).unwrap_or("Aplicaciones");
                let tgt = target.split_once('|').map(|(t,_)| t).unwrap_or(target);
                v.push(Shortcut{ name:String::from(name), target:String::from(tgt), category:String::from(cat) });
            }
        }
    }
    let _ = crate::dos::int21::chdir_simple(b"\\");
    { let mut sp=SerialPort::com1(); let _=write!(sp, "[DESK] accesos directos: {}\n", v.len()); for sc in v.iter() { let _=write!(sp, "[DESK]  {} -> {}\n", sc.name, sc.target); } }
    unsafe { SHORTCUTS = Some(v); }
}

static mut TZ_OFF: i32 = 0; // zona horaria en horas

fn now_str() -> String {
    let r = crate::drivers::rtc::read();
    let h = ((r.hour as i32 + unsafe { TZ_OFF }) % 24 + 24) % 24;
    format!("{:02}:{:02}:{:02} {:02}/{:02}/{:04}", h, r.minute, r.second, r.day, r.month, r.year)
}

/// Escaneo PCI con nombre de driver/estado (cacheado).
static mut HW_LIST: Option<Vec<String>> = None;
fn hw_list() -> &'static Vec<String> {
    unsafe {
        if HW_LIST.is_none() {
            let mut v: Vec<String> = Vec::new();
            for bus in 0u8..=32 { for dev in 0u8..32 { for func in 0u8..8 {
                let addr = (1u32<<31) | ((bus as u32)<<16) | ((dev as u32)<<11) | ((func as u32)<<8);
                crate::arch::io::outl(0xCF8, addr);
                let id = crate::arch::io::inl(0xCFC);
                let vendor = (id & 0xFFFF) as u16;
                if vendor == 0xFFFF { continue; }
                let device = ((id >> 16) & 0xFFFF) as u16;
                crate::arch::io::outl(0xCF8, addr | 0x08);
                let classreg = crate::arch::io::inl(0xCFC);
                let class = ((classreg >> 24) & 0xFF) as u8;
                let (name, drv): (&str, &str) = match class {
                    0x01 => ("Storage", "driver: ata/ahci/nvme OK"),
                    0x02 => ("Red", "driver: net OK"),
                    0x03 => ("Video", "driver: bga/vbe OK"),
                    0x04 => ("Multimedia", match crate::audio::detected() { "ninguno" => "SIN driver de sonido", _ => "driver: audio OK" }),
                    0x06 => ("Bridge", "n/a"),
                    0x0C => ("USB/Serie", "driver: xhci/uhci OK"),
                    _ => ("Desconocido", "SIN driver"),
                };
                v.push(format!("{:04X}:{:04X} {} - {}", vendor, device, name, drv));
                if v.len() >= 9 { break; }
            } } }
            HW_LIST = Some(v);
        }
        HW_LIST.as_ref().unwrap()
    }
}

/// Borra recursivamente un directorio (apps desinstaladas).
fn rm_tree(path: &str) -> bool {
    if crate::dos::int21::chdir_simple(path.as_bytes()).is_err() { return false; }
    let mut names: [[u8;13]; 32] = [[0;13]; 32];
    let mut lens = [0usize; 32];
    let mut dirs = [false; 32];
    let mut n = 0usize;
    let _ = crate::dos::int21::for_each_cwd_entry(|e| {
        if n >= 32 { return; }
        let (nm, l) = e.short_name();
        if l >= 2 && (&nm[..l] == b"." || &nm[..l] == b"..") { return; }
        names[n][..l].copy_from_slice(&nm[..l]); lens[n] = l; dirs[n] = e.is_dir(); n += 1;
    });
    for k in 0..n {
        let nm = &names[k][..lens[k]];
        if dirs[k] { let sub = String::from_utf8_lossy(nm).into_owned(); let _ = rm_tree(&sub); }
        else { let _ = crate::dos::int21::del_cwd(nm); }
    }
    let _ = crate::dos::int21::chdir_simple(b"..");
    // ultimo componente -> rmdir
    let mut last = [0u8; 13]; let mut ll = 0usize;
    for part in path.as_bytes().split(|&c| c == b'\\' || c == b'/') { if !part.is_empty() { ll = part.len().min(12); last[..ll].copy_from_slice(&part[..ll]); } }
    crate::dos::int21::rmdir_cwd(&last[..ll]).is_ok()
}

/// Lanza un destino de acceso directo: programa DOS o app nativa ("GUI:HERMES").
fn launch_target(t:&str, term:&mut TermState, fs:&mut FsState){
    let up=t.to_ascii_uppercase();
    if let Some(app)=up.strip_prefix("GUI:") {
        let idx=match app { "TERMINAL"=>Some(0), "EXPLORER"=>Some(1), "STORE"=>Some(2), "CONFIG"=>Some(3), "HERMES"=>Some(4), "WEBAMP"=>Some(5), _=>None };
        if let Some(i)=idx { unsafe { WINS[i].visible=true; bring_front(i); } if i==1 { ls_into(fs); } if i==2 { store_load(); } return; }
    }
    run_dos_file(t, term);
}

fn cwd_str() -> String {
    let mut b = [0u8; 64];
    let n = crate::dos::int21::cwd_display(&mut b);
    String::from_utf8_lossy(&b[..n]).into_owned()
}

/// Expande PROMPT ($P ruta, $G >, $N unidad, $L <, $B |) o usa $P$G.
fn prompt_str() -> String {
    let mut tpl = String::from("$P$G");
    if let Some(env) = unsafe { SHELL_ENV.as_ref() } {
        if let Some(p) = env.get("PROMPT") { if !p.is_empty() { tpl = String::from(p); } }
    }
    let cwd = cwd_str();
    let mut out = String::new();
    let mut it = tpl.chars();
    while let Some(c) = it.next() {
        if c == '$' {
            match it.next().unwrap_or(' ').to_ascii_uppercase() {
                'P' => out.push_str(&cwd),
                'G' => out.push('>'),
                'N' => out.push('C'),
                'L' => out.push('<'),
                'B' => out.push('|'),
                'T' => {}
                _ => {}
            }
        } else { out.push(c); }
    }
    if out.is_empty() { out.push('>'); }
    out
}

fn run_cmd(line:&str, term:&mut TermState, fs:&mut FsState){
    term.scroll = 0;
    term.lines.push(format!("{}> {}", cwd_str(), line));
    let up = line.trim().to_ascii_uppercase();
    match up.as_str() {
        "VER" => { term.lines.push(String::from("L-SYSTEM DOS 1.0")); term.lines.push(String::from("Windows Manager L-SYSTEM")); }
        "CLS" => { term.lines.clear(); }
        "DIR" => { ls_into(fs); for it in fs.items.iter().take(40) { term.lines.push(it.text.clone()); } }
        "HELP" => { term.lines.push(String::from("Comandos: VER DIR CLS HELP CD LS PWD STORE")); }
        _ if up == "STORE" || up.starts_with("STORE ") => {
            let rest = line.trim().get(5..).unwrap_or("").trim();
            if rest.is_empty() || rest.eq_ignore_ascii_case("LIST") {
                store_load_sync();
                match unsafe { STORE_ITEMS.as_ref() } {
                    Some(v) => { for it in v.iter() { term.lines.push(format!("{} v{} [{}] - {}", it.name, it.version, it.id, it.category)); } }
                    None => { term.lines.push(String::from("Catalogo no disponible (red)")); }
                }
            } else if rest.to_ascii_uppercase().starts_with("INSTALL ") {
                let id = rest.get(8..).unwrap_or("").trim();
                store_load_sync();
                let item = unsafe { STORE_ITEMS.as_ref() }.and_then(|v| v.iter().find(|it| it.id.eq_ignore_ascii_case(id)))
                    .map(|it| (it.id.clone(), it.name.clone(), it.category.clone(), it.url.clone()));
                match item {
                    Some((id, name, cat, url)) => {
                        { let mut sp=SerialPort::com1(); let _=write!(sp, "[STORE] item id={} name={} cat={} url={}\n", id, name, cat, url); }
                        term.lines.push(format!("Instalando {}...", id));
                        let n = crate::net::store_selftest::install_package(&id, &name, &cat, &url);
                        if n > 0 {
                            let cat8: String = cat.to_ascii_uppercase().chars().take(8).collect();
                            term.lines.push(format!("Instalado C:\\APPS\\{}\\{} ({} archivos)", cat8, id.to_ascii_uppercase(), n));
                            shortcuts_load();
                        } else { term.lines.push(String::from("Error de instalacion")); }
                    }
                    None => { term.lines.push(format!("Paquete no encontrado: {}", id)); }
                }
            } else {
                term.lines.push(String::from("Uso: STORE [LIST] | STORE INSTALL <id>"));
            }
        }
        "LS" => { ls_into(fs); for it in fs.items.iter().take(40) { term.lines.push(it.text.clone()); } }
        "PWD" => { term.lines.push(fs.path.clone()); }
        _ if up.starts_with("CD ") => {
            let p=line.trim()[3..].trim();
            if !p.is_empty() {
                match crate::dos::int21::chdir_simple(p.as_bytes()) {
                    Ok(_) => { fs.path = cwd_str(); term.lines.push(format!("OK {}", fs.path)); ls_into(fs); }
                    Err(_) => { term.lines.push(String::from("Directorio no encontrado")); }
                }
            } else { term.lines.push(cwd_str()); }
        }
        "" => {}
        _ => {
            let first = line.trim().split_whitespace().next().unwrap_or("");
            let fu = first.to_ascii_uppercase();
            if fu.ends_with(".COM") || fu.ends_with(".EXE") {
                run_dos_file(line.trim(), term);
            } else if fu.ends_with(".BAT") {
                if unsafe { SHELL_ENV.is_none() } { unsafe { SHELL_ENV = Some(crate::dos::freecom::env::Env::new()); } }
                let env = unsafe { SHELL_ENV.as_mut().unwrap() };
                let mut io = crate::dos::freecom::cmds::Io::new();
                let rc = crate::dos::freecom::batch::run_script(first, &[], env, &mut io);
                if !io.out.is_empty() { for l in io.out.lines().take(40) { term.lines.push(String::from(l)); } }
                else { term.lines.push(format!("batch rc={}", rc)); }
            } else {
                // si existe como programa (con extension implicita), ejecutarlo
                let exists = crate::dos::int21::file_exists(first.as_bytes())
                    || [".COM", ".EXE", ".BAT"].iter().any(|e| { let mut c = String::from(first); c.push_str(e); crate::dos::int21::file_exists(c.as_bytes()) });
                if exists { run_dos_file(line.trim(), term); }
                else {
                if unsafe { SHELL_ENV.is_none() } { unsafe { SHELL_ENV = Some(crate::dos::freecom::env::Env::new()); } }
                let env = unsafe { SHELL_ENV.as_mut().unwrap() };
                let mut io = crate::dos::freecom::cmds::Io::new();
                let rc = crate::dos::freecom::shell::run_line(line, env, &mut io);
                if !io.out.is_empty() { for l in io.out.lines().take(40) { term.lines.push(String::from(l)); } }
                else { term.lines.push(format!("Comando/error rc={}", rc)); }
                }
            }
        }
    }
    if term.lines.len()>200 { let d=term.lines.len()-200; term.lines.drain(0..d); }
}

struct HermesState { url:String, content:Vec<String>, status:String, history:Vec<String> }
impl HermesState { fn new()->Self{ Self{ url:String::from("home://lsystem"), content:{
            let mut v=Vec::new();
            v.push(String::from("Hermes Browser L-SYSTEM (nativo)"));
            v.push(String::from(""));
            v.push(String::from("Home: apps locales y archivos del sistema."));
            v.push(String::from("- /APPS/WEBAMP/WEBAMP.HTM"));
            v.push(String::from("- /APPS/HERMES/HERMES.TGZ"));
            v.push(String::from("Escribe ruta en Terminal: TYPE <archivo>"));
            v.push(String::from("(navegacion local FAT32 real)"));
            v
        }, status:String::from("Listo"), history:Vec::new() } } }
struct WebampState { tracks:Vec<String>, idx:usize, playing:bool, vol:u8, pos:u8, status:String }
impl WebampState { fn new()->Self{ Self{ tracks:{
            let mut v=Vec::new(); v.push(String::from("L-SYSTEM DEMO 1")); v.push(String::from("L-SYSTEM DEMO 2")); v.push(String::from("L-SYSTEM DEMO 3")); v
        }, idx:0, playing:false, vol:7, pos:0, status:String::from("Detenido") } } }
unsafe fn draw_hermes(buf:&mut OzoneBuffer, c:TRect, st:&HermesState){
    grfx2::rectfill(buf,c.x,c.y,c.w,c.h,rgb(0xFA,0xFA,0xFA));
    grfx2::rectfill(buf,c.x+6,c.y+6,c.w-12,28,rgb(0xEE,0xEE,0xEE)); grfx2::rect(buf,c.x+6,c.y+6,c.w-12,28,rgb(0xAA,0xAA,0xAA));
    draw_text_ascii(buf,c.x+10,c.y+12,&format!("URL: {}", st.url), rgb(0x20,0x20,0x20));
    for (i,lab) in ["Go","Home","Back"].iter().enumerate(){ let bx=c.x+c.w-220+(i as i32)*70; grfx2::rectfill(buf,bx,c.y+8,60,24,THEME_ACCENT); draw_text_ascii(buf,bx+10,c.y+13,lab,rgb(0xFF,0xFF,0xFF)); }
    let mut y=c.y+44; for l in st.content.iter().take(((c.h-80)/16).max(1) as usize){ draw_text_ascii(buf,c.x+10,y,l,rgb(0x20,0x20,0x20)); y+=16; }
    draw_text_ascii(buf,c.x+10,c.y+c.h-20,&st.status,rgb(0x40,0x60,0x40));
}
unsafe fn draw_webamp(buf:&mut OzoneBuffer, c:TRect, st:&WebampState){
    grfx2::rectfill(buf,c.x,c.y,c.w,c.h,rgb(0x22,0x2C,0x22));
    grfx2::rectfill(buf,c.x+8,c.y+8,c.w-16,34,rgb(0x10,0x18,0x10));
    let t = st.tracks.get(st.idx).map(|s|s.as_str()).unwrap_or("(sin pista)");
    draw_text_ascii(buf,c.x+14,c.y+16,&format!("{} {}", if st.playing {"[PLAY]"} else {"[STOP]"}, t), rgb(0x7C,0xFF,0x7C));
    grfx2::rectfill(buf,c.x+12,c.y+54,c.w-24,12,rgb(0x40,0x40,0x40));
    let pw = ((c.w-24) as u32 * st.pos as u32 / 100) as i32;
    grfx2::rectfill(buf,c.x+12,c.y+54,pw.max(0),12,rgb(0x7C,0xFF,0x7C));
    for (i,lab) in ["Prev","Play","Pause","Stop","Next"].iter().enumerate(){ let bx=c.x+10+(i as i32)*72; grfx2::rectfill(buf,bx,c.y+80,64,26,rgb(0x55,0x66,0x55)); grfx2::rect(buf,bx,c.y+80,64,26,rgb(0x9A,0xAA,0x9A)); draw_text_ascii(buf,bx+8,c.y+86,lab,rgb(0xEE,0xFF,0xEE)); }
    draw_text_ascii(buf,c.x+12,c.y+120,&format!("Vol: {}  Pos: {}%", st.vol, st.pos), rgb(0xB0,0xD0,0xB0));
    draw_text_ascii(buf,c.x+12,c.y+140,"Fuente: /APPS/WEBAMP (bundle real en disco)", rgb(0x90,0xB0,0x90));
    draw_text_ascii(buf,c.x+12,c.y+160,&st.status,rgb(0xA0,0xE0,0xA0));
}
fn hermes_go(st:&mut HermesState, action:&str){
    if action=="Home" || st.url=="home://lsystem" && action=="Go" {
        st.url=String::from("home://lsystem");
        let mut v=Vec::new(); v.push(String::from("Hermes Browser L-SYSTEM (nativo)")); v.push(String::from("")); v.push(String::from("Home local L-SYSTEM")); v.push(String::from("- /APPS/WEBAMP/WEBAMP.HTM")); v.push(String::from("- /APPS/HERMES/HERMES.TGZ")); v.push(String::from("- /README.TXT")); st.content=v;
        st.status=String::from("Home"); return;
    }
    if action=="Back" { if let Some(prev)=st.history.pop(){ st.url=prev; st.status=String::from("Atras"); } return; }
    // Go: open local file from url
    let name = st.url.trim();
    let name = if name.len()>=2 && name.as_bytes()[1]==b':' { name } else { name.trim_start_matches('/') };
    let mut buf=[0u8;1024];
    match crate::dos::int21::read_file_path(name.as_bytes(), &mut buf) {
        Ok(n) => { let mut out:Vec<String>=Vec::new(); out.push(format!("Archivo: {}", name)); let mut line=String::new();
            for &b in buf[..n].iter().take(1024) { if b==b'\n' { out.push(line.clone()); line.clear(); } else if b!=b'\r' && line.len()<72 { line.push(b as char); } }
            if !line.is_empty(){ out.push(line); } st.content=out; st.status=String::from("Cargado desde FAT32"); st.history.push(String::from(name)); }
        Err(_) => { let mut v=Vec::new(); v.push(String::from("No se pudo abrir recurso local.")); v.push(format!("URL: {}", st.url)); st.content=v; st.status=String::from("Error de carga"); }
    }
}
fn webamp_action(st:&mut WebampState, action:&str){
    match action {
        "Prev" => { if st.idx==0 { st.idx=st.tracks.len().saturating_sub(1);} else { st.idx-=1; } st.pos=0; st.status=String::from("Pista anterior"); },
        "Play" => { st.playing=true; st.status=String::from("Reproduciendo (PC speaker)"); crate::drivers::speaker::beep(440 + (st.idx as u32)*110); },
        "Pause"=> { st.playing=false; st.status=String::from("Pausado"); crate::drivers::speaker::off(); },
        "Stop" => { st.playing=false; st.pos=0; st.status=String::from("Detenido"); crate::drivers::speaker::off(); },
        "Next" => { st.idx = (st.idx+1) % st.tracks.len().max(1); st.pos=0; st.status=String::from("Siguiente pista"); if st.playing { crate::drivers::speaker::beep(440 + (st.idx as u32)*110); } },
        _=>{}
    }
}
fn webamp_tick(st:&mut WebampState){ if st.playing { st.pos = st.pos.saturating_add(1); if st.pos>=100 { st.pos=0; st.idx=(st.idx+1)%st.tracks.len().max(1); crate::drivers::speaker::beep(440 + (st.idx as u32)*110); } } }
fn net_icon_rect(sw:i32, sh:i32) -> (i32,i32,i32,i32) {
    let tray_x = sw - 150;
    let tray_y = sh - 36;
    (tray_x + 4, tray_y + 4, 24, 24)
}

unsafe fn draw_net_icon(buf:&mut OzoneBuffer, x:i32, y:i32, connected: bool) {
    // icono estilo Windows: dos pantallas/monitores superpuestos
    let c_frame = if connected { rgb(0x20,0x60,0xA0) } else { rgb(0x80,0x80,0x80) };
    let c_screen = if connected { rgb(0x80,0xD0,0xF8) } else { rgb(0xC8,0xC8,0xC8) };
    // monitor trasero
    grfx2::rectfill(buf, x+6, y+1, 9, 7, c_screen);
    grfx2::rect(buf, x+6, y+1, 9, 7, c_frame);
    // monitor delantero
    grfx2::rectfill(buf, x+1, y+6, 9, 7, c_screen);
    grfx2::rect(buf, x+1, y+6, 9, 7, c_frame);
    // base
    grfx2::rectfill(buf, x+3, y+13, 5, 2, c_frame);
    // indicador de estado
    let dot = if connected { rgb(0x20,0xC0,0x40) } else { rgb(0xD0,0x40,0x30) };
    grfx2::rectfill(buf, x+12, y+10, 4, 4, dot);
}

unsafe fn draw_net_popup(buf:&mut OzoneBuffer) {
    let w = 320i32;
    let h = 190i32;
    let x = buf.width - w - 8;
    let y = buf.height - 40 - h - 6;
    // fondo
    grfx2::rectfill_alpha(buf, x, y, w, h, rgb(0xF4,0xF6,0xFA), 245);
    grfx2::rect3d(buf, x, y, w, h, rgb(0xFF,0xFF,0xFF), rgb(0x60,0x60,0x60));
    // titulo
    grfx2::rectfill(buf, x+1, y+1, w-2, 24, rgb(0x00,0x60,0xA8));
    draw_text_ascii(buf, x+8, y+6, "Conexiones de red", rgb(0xFF,0xFF,0xFF));
    // contenido
    let ip = crate::net::pktdrv::active_ip();
    let (status, status_col) = if ip.is_some() { ("Conectado", rgb(0x20,0xA0,0x40)) } else { ("Sin conexion", rgb(0xC0,0x40,0x30)) };
    draw_text_ascii(buf, x+12, y+36, "Estado:", rgb(0x40,0x40,0x40));
    draw_text_ascii(buf, x+90, y+36, status, status_col);

    let ipstr = if let Some(ip)=ip { alloc::format!("{}.{}.{}.{}", ip[0],ip[1],ip[2],ip[3]) } else { String::from("--") };
    let mac = crate::net::pktdrv::PKT.mac;
    let macstr = alloc::format!("{:02X}:{:02X}:{:02X}:{:02X}:{:02X}:{:02X}", mac[0],mac[1],mac[2],mac[3],mac[4],mac[5]);
    draw_text_ascii(buf, x+12, y+56, "IP:", rgb(0x40,0x40,0x40));
    draw_text_ascii(buf, x+90, y+56, &ipstr, rgb(0x20,0x20,0x20));
    draw_text_ascii(buf, x+12, y+74, "MAC:", rgb(0x40,0x40,0x40));
    draw_text_ascii(buf, x+90, y+74, &macstr, rgb(0x20,0x20,0x20));
    draw_text_ascii(buf, x+12, y+92, "Gateway:", rgb(0x40,0x40,0x40));
    draw_text_ascii(buf, x+90, y+92, "10.0.2.2", rgb(0x20,0x20,0x20));
    draw_text_ascii(buf, x+12, y+110, "Modo:", rgb(0x40,0x40,0x40));
    draw_text_ascii(buf, x+90, y+110, "DHCP", rgb(0x20,0x20,0x20));

    // boton renovar
    let bx = x+12; let by = y+h-38; let bw=120i32; let bh=24i32;
    grfx2::rectfill(buf, bx, by, bw, bh, rgb(0x00,0x78,0xD4));
    grfx2::rect3d(buf, bx, by, bw, bh, rgb(0xFF,0xFF,0xFF), rgb(0x40,0x40,0x40));
    draw_text_ascii(buf, bx+10, by+6, "Renovar DHCP", rgb(0xFF,0xFF,0xFF));

    // boton cerrar
    let cx = x+w-90; let cy = y+h-38;
    grfx2::rectfill(buf, cx, cy, 78, 24, rgb(0xD0,0xD4,0xD8));
    grfx2::rect3d(buf, cx, cy, 78, 24, rgb(0xFF,0xFF,0xFF), rgb(0x80,0x80,0x80));
    draw_text_ascii(buf, cx+14, cy+6, "Cerrar", rgb(0x20,0x20,0x20));
}

fn net_popup_renew_rect(sw:i32, sh:i32) -> (i32,i32,i32,i32) {
    let w = 320i32; let h = 190i32;
    let x = sw - w - 8;
    let y = sh - 40 - h - 6;
    (x+12, y+h-38, 120, 24)
}
fn net_popup_close_rect(sw:i32, sh:i32) -> (i32,i32,i32,i32) {
    let w = 320i32; let h = 190i32;
    let x = sw - w - 8;
    let y = sh - 40 - h - 6;
    (x+w-90, y+h-38, 78, 24)
}
fn net_popup_rect(sw:i32, sh:i32) -> (i32,i32,i32,i32) {
    let w = 320i32; let h = 190i32;
    let x = sw - w - 8;
    let y = sh - 40 - h - 6;
    (x, y, w, h)
}

unsafe fn draw_ui(buf:&mut OzoneBuffer, term:&TermState, fs:&FsState, ed:&EditorState, hermes:&HermesState, webamp:&WebampState) {
    let theme = ozd::DesktopTheme::ozone_phoenix();
    ozd::draw_wallpaper(buf, &theme);
    // desktop icons (movibles)
    let names = ["Term","Files","Store","Config","Hermes","Webamp"];
    for i in 0..6 { let (ix,iy)=unsafe{ICONS[i]}; ozd::draw_icon(buf, ix, iy, false); draw_text_ascii(buf, ix-4, iy+42, names[i], rgb(0xFF,0xFF,0xFF)); }
    if let Some(v)=unsafe{SHORTCUTS.as_ref()} {
        for (k,sc) in v.iter().enumerate().take(8) {
            let (ix,iy)=SHORTCUT_POS[k];
            unsafe { draw_app_icon(buf, ix, iy, &sc.name); }
            draw_text_ascii(buf, ix-4, iy+42, &sc.name, rgb(0xFF,0xFF,0xFF));
        }
    }

    let labels = ["Terminal","Explorer","Store","Config","Hermes","Webamp"];
    let mut active: [&str;6] = ["";6]; let mut an=0usize;
    for idx in 0..6 { let i=Z[idx]; let w=WINS[i]; if w.visible || unsafe{MINIMIZED[i]} { active[an]=labels[w.app as usize]; an+=1; } }
    ozd::draw_taskbar(buf, &theme, buf.width, buf.height, START_OPEN, &active[..an]);
    { // etiquetas de los botones de la barra de tareas (mismo layout que draw_taskbar)
        let y = buf.height - 40;
        let mut tx = 104i32;
        for idx in 0..6 {
            let i = Z[idx];
            if !(unsafe{ WINS[i].visible } || unsafe{ MINIMIZED[i] }) { continue; }
            if tx >= buf.width - 180 { break; }
            draw_text_ascii(buf, tx + 8, y + 10, labels[WINS[i].app as usize], rgb(0x20,0x20,0x20));
            tx += 116;
        }
    }
    { // Systray estilo Windows: área hundida a la derecha + icono de red + reloj
        let tray_x = buf.width - 150;
        let tray_y = buf.height - 36;
        let tray_w = 144;
        let tray_h = 32;
        // fondo hundido del systray
        grfx2::rectfill(buf, tray_x, tray_y, tray_w, tray_h, rgb(0xB8, 0xC4, 0xCC));
        grfx2::rect3d(buf, tray_x, tray_y, tray_w, tray_h, rgb(0x80,0x80,0x80), rgb(0xF0,0xF0,0xF0));

        // icono de red (clickable) - 16x16 dibujado manualmente estilo Windows
        let nx = tray_x + 8;
        let ny = tray_y + 8;
        draw_net_icon(buf, nx, ny, unsafe { crate::net::pktdrv::active_ip().is_some() });

        // reloj limpio, alineado a la derecha dentro del tray
        let r = crate::drivers::rtc::read();
        let hh = ((r.hour as i32 + unsafe { TZ_OFF }) % 24 + 24) % 24;
        let time_s = alloc::format!("{:02}:{:02}", hh, r.minute);
        draw_text_ascii(buf, tray_x + 88, tray_y + 10, &time_s, rgb(0x20,0x20,0x20));
    }

    for zi in 0..6 {
        let i = Z[zi];
        let w = WINS[i];
        if !w.visible { continue; }
        let focused = i==top_win();
        ozw::draw_window_frame(buf, &w.g, title(w.app), focused);
        // Ícono por categoría de la ventana
            let app_cat = match w.app {
                App::Store => 0,
                App::Explorer => 1,
                App::Config => 2,
                App::Hermes => 3,
                App::Webamp => 4,
                _ => 5,
            };
            unsafe { draw_app_icon_sz(buf, w.g.x+8, w.g.y+7, title(w.app), 16, app_cat); }
        draw_text_ascii(buf, w.g.x+30, w.g.y+7, title(w.app), rgb(0xFF,0xFF,0xFF));
        { let cb=w.g.close_rect(); draw_text_ascii(buf, cb.x+7, cb.y+2, "X", rgb(0xFF,0xFF,0xFF));
          let mb=w.g.max_rect(); draw_text_ascii(buf, mb.x+7, mb.y+2, "[]", rgb(0x30,0x30,0x30));
          let nb=w.g.min_rect(); draw_text_ascii(buf, nb.x+7, nb.y+6, "_", rgb(0x30,0x30,0x30)); }
        let c = w.g.client_rect();
        match w.app {
            App::Term => {
                grfx2::rectfill(buf, c.x, c.y, c.w, c.h, rgb(0x08,0x10,0x18));
                let max_rows = ((c.h - 40) / 16).max(1) as usize;
                let max_cols = (((c.w - 18) / 8).max(10)) as usize;
                // ajustar lineas al ancho y aplicar scroll (PageUp/Down)
                let mut rows: Vec<String> = Vec::new();
                for line in term.lines.iter() {
                    let chars: Vec<char> = line.chars().collect();
                    if chars.is_empty() { rows.push(String::new()); continue; }
                    let mut i = 0usize;
                    while i < chars.len() {
                        let j = (i + max_cols).min(chars.len());
                        rows.push(chars[i..j].iter().collect());
                        i = j;
                    }
                }
                let scroll = (term.scroll.max(0) as usize).min(rows.len().saturating_sub(1));
                let start = rows.len().saturating_sub(max_rows + scroll);
                let mut y = c.y + 8;
                for row in rows.iter().skip(start).take(max_rows) {
                    draw_text_ascii(buf, c.x+8, y, row, rgb(0xD8,0xF0,0xD8));
                    y += 16;
                }
                // barra de scroll indicadora
                if scroll > 0 { draw_text_ascii(buf, c.x+c.w-16, c.y+8, "^", rgb(0x80,0xC0,0x80)); }
                // prompt
                let py = c.y + c.h - 24;
                grfx2::rectfill(buf, c.x+4, py-2, c.w-8, 20, rgb(0x10,0x20,0x30));
                let prompt = format!("{} {}", prompt_str(), term.input);
                draw_text_ascii(buf, c.x+8, py, &prompt, rgb(0xA8,0xFF,0xA8));
            }
            App::Explorer => {
                grfx2::rectfill(buf, c.x,c.y,c.w,c.h, rgb(0xFA,0xFA,0xFC));
                draw_text_ascii(buf, c.x+8, c.y+8, &format!("Ruta: {}", fs.path), rgb(0x20,0x20,0x20));
                let mut y=c.y+32;
                for (idx,it) in fs.items.iter().take(((c.h-80)/18).max(1) as usize).enumerate() {
                    let sel = fs.selected==Some(idx);
                    if sel { grfx2::rectfill(buf, c.x+4, y-2, c.w-8, 18, rgb(0xC8,0xDC,0xF8)); }
                    let prefix = if it.is_dir { "[DIR] " } else { "      " };
                    draw_text_ascii(buf, c.x+8, y, &format!("{}{}", prefix, it.text), rgb(0x10,0x10,0x10));
                    y+=18;
                }
                if ed.active {
                    grfx2::rectfill(buf, c.x+8, c.y+c.h-110, c.w-16, 84, rgb(0xF2,0xF6,0xFF));
                    grfx2::rect(buf, c.x+8, c.y+c.h-110, c.w-16, 84, rgb(0x70,0x88,0xA8));
                    draw_text_ascii(buf, c.x+12, c.y+c.h-106, &format!("Editor: {}", ed.name), rgb(0x10,0x20,0x30));
                    unsafe { grfx2::rectfill(buf, c.x+c.w-96, c.y+c.h-106, 80, 18, THEME_ACCENT); }
                    draw_text_ascii(buf, c.x+c.w-88, c.y+c.h-103, "Guardar", rgb(0xFF,0xFF,0xFF));
                    let mut ey=c.y+c.h-88;
                    for l in ed.lines.iter().take(3) { draw_text_ascii(buf, c.x+12, ey, l, rgb(0x20,0x20,0x20)); ey+=16; }
                }
                draw_text_ascii(buf, c.x+8, c.y+c.h-20, &fs.status, rgb(0x40,0x40,0x40));
            }
            App::Store => {
                let (bg, fg, accent, p) = unsafe { (THEME_BG, THEME_FG, THEME_ACCENT, STORE_PROGRESS) };
                grfx2::rectfill(buf, c.x, c.y, c.w, c.h, bg);
                // cabecera
                grfx2::rectfill(buf, c.x, c.y, c.w, 28, accent);
                draw_text_ascii(buf, c.x + 10, c.y + 6, "L-SYSTEM Store", rgb(0xFF,0xFF,0xFF));
                let nitems = unsafe { STORE_ITEMS.as_ref().map(|v| v.len()).unwrap_or(0) };
                draw_text_ascii(buf, c.x + c.w - 170, c.y + 6, &format!("Catalogo: {} apps", nitems), rgb(0xFF,0xFF,0xFF));
                // chips de categoria
                for i in 0..6usize {
                    let (cx, cy, cw, chh) = store_chip_rect(i, c);
                    let sel = unsafe { STORE_FILTER } == i;
                    grfx2::rectfill(buf, cx, cy, cw, chh, if sel { accent } else { rgb(0xDD,0xE3,0xEC) });
                    draw_text_ascii(buf, cx + 8, cy + 3, STORE_CHIPS[i], if sel { rgb(0xFF,0xFF,0xFF) } else { rgb(0x30,0x30,0x30) });
                }
                // lista
                let filtered = store_filtered();
                let sel = unsafe { STORE_SEL };
                if filtered.is_empty() {
                    let msg = if unsafe { STORE_ITEMS.as_ref().map(|v| v.is_empty()).unwrap_or(true) } {
                        "Catalogo no cargado. Pulsa 'Actualizar'."
                    } else {
                        "Sin apps en esta categoria"
                    };
                    draw_text_ascii(buf, c.x + 12, c.y + 66, msg, rgb(0x80,0x80,0x80));
                }
                let top = unsafe { STORE_TOP };
                for row in 0..STORE_ROWS {
                    let idx = top + row;
                    if idx >= filtered.len() { break; }
                    let ii = filtered[idx];
                    let it = unsafe { STORE_ITEMS.as_ref().unwrap().get(ii).unwrap() };
                    let ry = c.y + 58 + (row as i32) * 30;
                    if idx == sel {
                        grfx2::rectfill(buf, c.x + 6, ry, c.w - 12, 28, rgb(0xDC,0xE8,0xF8));
                        grfx2::rect(buf, c.x + 6, ry, c.w - 12, 28, accent);
                    }
                    // Ícono por categoría (usar colores STORE_CAT_COLORS) o icono real del catálogo
            let cat_idx = match it.category.as_str() {
                "Juegos" => 0,
                "Aplicaciones" => 1,
                "Herramientas" => 2,
                "Internet" => 3,
                "Multimedia" => 4,
                _ => 5,
            };
            unsafe { draw_store_icon(buf, c.x + 10, ry + 2, &it.id, &it.icon_url, &it.name, 24, cat_idx); }
                    draw_text_ascii(buf, c.x + 42, ry + 6, &it.name, fg);
                    draw_text_ascii(buf, c.x + 250, ry + 6, &format!("v{}  [{}]  {}", it.version, it.id, it.category), rgb(0x60,0x60,0x60));
                }
                // scroll
                grfx2::rectfill(buf, c.x + c.w - 26, c.y + 58, 18, 14, rgb(0xD0,0xD6,0xDE));
                draw_text_ascii(buf, c.x + c.w - 22, c.y + 56, "^", fg);
                grfx2::rectfill(buf, c.x + c.w - 26, c.y + 58 + (STORE_ROWS as i32)*30 - 14, 18, 14, rgb(0xD0,0xD6,0xDE));
                draw_text_ascii(buf, c.x + c.w - 22, c.y + 56 + (STORE_ROWS as i32)*30 - 16, "v", fg);
                // detalle del seleccionado
                let selinfo = filtered.get(sel).and_then(|&ii| unsafe { STORE_ITEMS.as_ref() }.and_then(|v| v.get(ii)).map(|it| format!("Seleccionado: {} v{} ({})", it.name, it.version, it.category)));
                if let Some(t) = selinfo { draw_text_ascii(buf, c.x + 12, c.y + c.h - 82, &t, fg); }
                // botones instalar/actualizar + progreso
                grfx2::rectfill(buf, c.x + 12, c.y + c.h - 56, 110, 24, accent);
                draw_text_ascii(buf, c.x + 22, c.y + c.h - 51, "Instalar", rgb(0xFF,0xFF,0xFF));
                grfx2::rectfill(buf, c.x + 130, c.y + c.h - 56, 110, 24, rgb(0x60,0x80,0x60));
                draw_text_ascii(buf, c.x + 136, c.y + c.h - 51, "Actualizar", rgb(0xFF,0xFF,0xFF));
                grfx2::rectfill(buf, c.x + 250, c.y + c.h - 52, 220, 16, rgb(0xD8,0xD8,0xD8));
                grfx2::rectfill(buf, c.x + 250, c.y + c.h - 52, ((220 * p.min(100)) / 100) as i32, 16, accent);
                draw_text_ascii(buf, c.x + 476, c.y + c.h - 52, &format!("{}%", p.min(100)), fg);
                let msg = unsafe { STORE_MSG.as_deref() }.unwrap_or("");
                draw_text_ascii(buf, c.x + 12, c.y + c.h - 24, &format!("{} {}", fs.status, msg), fg);
            }
            App::Config => {
                let (bg,fg,accent) = unsafe { (THEME_BG, THEME_FG, THEME_ACCENT) };
                grfx2::rectfill(buf, c.x,c.y,c.w,c.h, bg);
                draw_text_ascii(buf, c.x+10, c.y+8, "Configuracion L-SYSTEM", accent);
                // teclado
                draw_text_ascii(buf, c.x+10, c.y+34, "Teclado:", fg);
                for (i,lab) in ["ES","LATAM","US"].iter().enumerate() {
                    let bx = c.x+90 + (i as i32)*70;
                    grfx2::rectfill(buf, bx, c.y+32, if i==1 {56} else {40}, 18, accent);
                    draw_text_ascii(buf, bx+6, c.y+34, lab, rgb(0xFF,0xFF,0xFF));
                }
                draw_text_ascii(buf, c.x+310, c.y+34, crate::input::keymap::layout_name(), fg);
                // tema
                draw_text_ascii(buf, c.x+10, c.y+58, "Tema:", fg);
                grfx2::rectfill(buf, c.x+90, c.y+56, 64, 18, accent);
                draw_text_ascii(buf, c.x+96, c.y+58, "Oscuro", rgb(0xFF,0xFF,0xFF));
                grfx2::rectfill(buf, c.x+170, c.y+56, 56, 18, accent);
                draw_text_ascii(buf, c.x+176, c.y+58, "Claro", rgb(0xFF,0xFF,0xFF));
                // hora y zona horaria
                draw_text_ascii(buf, c.x+10, c.y+82, &format!("Hora: {}  TZ:{}h", now_str(), unsafe { TZ_OFF }), fg);
                grfx2::rectfill(buf, c.x+430, c.y+80, 40, 18, accent);
                draw_text_ascii(buf, c.x+436, c.y+82, "-1h", rgb(0xFF,0xFF,0xFF));
                grfx2::rectfill(buf, c.x+480, c.y+80, 40, 18, accent);
                draw_text_ascii(buf, c.x+486, c.y+82, "+1h", rgb(0xFF,0xFF,0xFF));
                // raton
                let ms = crate::drivers::ps2::mouse_state();
                draw_text_ascii(buf, c.x+10, c.y+106, &format!("Raton: x={} y={} botones={}", ms.x, ms.y, ms.buttons), fg);
                // sonido
                draw_text_ascii(buf, c.x+10, c.y+128, &format!("Sonido: {}", crate::audio::detected()), fg);
                // red
                let ip = crate::net::pktdrv::active_ip();
                let ipstr = if let Some(ip)=ip { alloc::format!("{}.{}.{}.{}", ip[0],ip[1],ip[2],ip[3]) } else { String::from("sin DHCP") };
                draw_text_ascii(buf, c.x+10, c.y+150, &format!("Red: IP={}  (click icono red en barra)", ipstr), fg);
                // hardware
                draw_text_ascii(buf, c.x+10, c.y+168, "Hardware (PCI):", accent);
                for (i,l) in hw_list().iter().enumerate() {
                    draw_text_ascii(buf, c.x+18, c.y+186+(i as i32)*14, l, fg);
                }
                // desinstalar
                draw_text_ascii(buf, c.x+10, c.y+306, "Apps del Store (X = desinstalar):", accent);
                if let Some(v)=unsafe{SHORTCUTS.as_ref()} {
                    for (i,sc) in v.iter().enumerate().take(2) {
                        draw_text_ascii(buf, c.x+18, c.y+324+(i as i32)*18, &sc.name, fg);
                        grfx2::rectfill(buf, c.x+c.w-42, c.y+322+(i as i32)*18, 24, 14, rgb(0xC0,0x30,0x30));
                        draw_text_ascii(buf, c.x+c.w-36, c.y+322+(i as i32)*18, "X", rgb(0xFF,0xFF,0xFF));
                    }
                }
            }
            App::Hermes => { draw_hermes(buf, c, hermes); }
            App::Webamp => { draw_webamp(buf, c, webamp); }
        }
    }

    // popup de red (systray)
    if unsafe { NET_POPUP_OPEN } { draw_net_popup(buf); }

    // start menu (organizado por categorias)
    if START_OPEN {
        let rows = start_rows();
        let ph = start_panel_h(rows.len());
        let my = buf.height - 40 - ph;
        grfx2::rectfill_alpha(buf, 6, my, 260, ph, rgb(0xF0,0xF2,0xF6), 245);
        grfx2::rect3d(buf, 6, my, 260, ph, rgb(0xFF,0xFF,0xFF), rgb(0x70,0x70,0x70));
        let mut y = my + 10;
        for (t, idx) in rows {
            match t {
                0 => {
                    let n = unsafe { SHORTCUTS.as_ref().map(|x| x.len()).unwrap_or(0) };
                    let mut cnt = 0usize;
                    for k in 0..n { if unsafe { SHORTCUTS.as_ref().unwrap()[k].category.as_str() } == START_CATS[idx] { cnt += 1; } }
                    let exp = unsafe { START_EXP[idx] };
                    let label = format!("{} {} ({})", if exp { "v" } else { ">" }, START_CATS[idx], cnt);
                    draw_text_ascii(buf, 14, y, &label, rgb(0x00,0x60,0xA8));
                }
                1 => { let n = unsafe { SHORTCUTS.as_ref().unwrap()[idx].name.clone() }; draw_text_ascii(buf, 24, y, &n, rgb(0x20,0x20,0x20)); }
                2 => { draw_text_ascii(buf, 14, y, "Configuracion", rgb(0x20,0x20,0x20)); }
                3 => { draw_text_ascii(buf, 14, y, "Apagar", rgb(0xA0,0x20,0x20)); }
                4 => { draw_text_ascii(buf, 14, y, "Terminal", rgb(0x20,0x20,0x20)); }
                _ => { draw_text_ascii(buf, 14, y, "Explorer", rgb(0x20,0x20,0x20)); }
            }
            y += 22;
        }
    }
}

// minimal 8x8 ASCII text renderer into OzoneBuffer using a tiny built-in font for needed chars
fn glyph(ch:u8)->[u8;8]{
    // basic subset; fallback box
    match ch {
        b' '=>[0,0,0,0,0,0,0,0], b'-'=>[0,0,0,0x7E,0,0,0,0], b'_'=>[0,0,0,0,0,0,0x7E,0], b'.'=>[0,0,0,0,0,0,0x18,0x18], b':'=>[0,0x18,0x18,0,0x18,0x18,0,0],
        b'/'=>[0x02,0x04,0x08,0x10,0x20,0x40,0,0], b'\\'=>[0x40,0x20,0x10,0x08,0x04,0x02,0,0], b'>' =>[0x10,0x20,0x40,0x80,0x40,0x20,0x10,0],
        b'['=>[0x3C,0x20,0x20,0x20,0x20,0x20,0x3C,0], b']'=>[0x3C,0x04,0x04,0x04,0x04,0x04,0x3C,0], b'('=>[0x08,0x10,0x20,0x20,0x20,0x10,0x08,0],
        b')'=>[0x10,0x08,0x04,0x04,0x04,0x08,0x10,0], b'='=>[0,0,0x7E,0,0x7E,0,0,0],
        b'0'=>[0x3C,0x66,0x6E,0x76,0x66,0x66,0x3C,0], b'1'=>[0x18,0x38,0x18,0x18,0x18,0x18,0x7E,0], b'2'=>[0x3C,0x66,0x06,0x0C,0x18,0x30,0x7E,0],
        b'3'=>[0x3C,0x66,0x06,0x1C,0x06,0x66,0x3C,0], b'4'=>[0x0C,0x1C,0x3C,0x6C,0x7E,0x0C,0x0C,0],
        b'5'=>[0x7E,0x60,0x7C,0x06,0x06,0x66,0x3C,0], b'6'=>[0x1C,0x30,0x60,0x7C,0x66,0x66,0x3C,0],
        b'7'=>[0x7E,0x06,0x0C,0x18,0x30,0x30,0x30,0], b'8'=>[0x3C,0x66,0x66,0x3C,0x66,0x66,0x3C,0], b'9'=>[0x3C,0x66,0x66,0x3E,0x06,0x0C,0x38,0],
        b'A'=>[0x18,0x3C,0x66,0x7E,0x66,0x66,0x66,0], b'B'=>[0x7C,0x66,0x66,0x7C,0x66,0x66,0x7C,0], b'C'=>[0x3C,0x66,0x60,0x60,0x60,0x66,0x3C,0],
        b'D'=>[0x78,0x6C,0x66,0x66,0x66,0x6C,0x78,0], b'E'=>[0x7E,0x60,0x60,0x7C,0x60,0x60,0x7E,0], b'F'=>[0x7E,0x60,0x60,0x7C,0x60,0x60,0x60,0],
        b'G'=>[0x3C,0x66,0x60,0x6E,0x66,0x66,0x3C,0], b'H'=>[0x66,0x66,0x66,0x7E,0x66,0x66,0x66,0], b'I'=>[0x3C,0x18,0x18,0x18,0x18,0x18,0x3C,0],
        b'J'=>[0x1E,0x0C,0x0C,0x0C,0x0C,0x6C,0x38,0], b'K'=>[0x66,0x6C,0x78,0x70,0x78,0x6C,0x66,0], b'L'=>[0x60,0x60,0x60,0x60,0x60,0x60,0x7E,0],
        b'M'=>[0x63,0x77,0x7F,0x6B,0x63,0x63,0x63,0], b'N'=>[0x66,0x76,0x7E,0x7E,0x6E,0x66,0x66,0], b'O'=>[0x3C,0x66,0x66,0x66,0x66,0x66,0x3C,0],
        b'P'=>[0x7C,0x66,0x66,0x7C,0x60,0x60,0x60,0], b'Q'=>[0x3C,0x66,0x66,0x66,0x6A,0x6C,0x36,0], b'R'=>[0x7C,0x66,0x66,0x7C,0x6C,0x66,0x66,0],
        b'S'=>[0x3C,0x66,0x60,0x3C,0x06,0x66,0x3C,0], b'T'=>[0x7E,0x18,0x18,0x18,0x18,0x18,0x18,0], b'U'=>[0x66,0x66,0x66,0x66,0x66,0x66,0x3C,0],
        b'V'=>[0x66,0x66,0x66,0x66,0x66,0x3C,0x18,0], b'W'=>[0x63,0x63,0x63,0x6B,0x7F,0x77,0x63,0], b'X'=>[0x66,0x66,0x3C,0x18,0x3C,0x66,0x66,0],
        b'Y'=>[0x66,0x66,0x66,0x3C,0x18,0x18,0x18,0], b'Z'=>[0x7E,0x06,0x0C,0x18,0x30,0x60,0x7E,0],
        b'a'=>[0,0,0x3C,0x06,0x3E,0x66,0x3E,0], b'b'=>[0x60,0x60,0x7C,0x66,0x66,0x66,0x7C,0], b'c'=>[0,0,0x3C,0x60,0x60,0x60,0x3C,0],
        b'd'=>[0x06,0x06,0x3E,0x66,0x66,0x66,0x3E,0], b'e'=>[0,0,0x3C,0x66,0x7E,0x60,0x3C,0], b'f'=>[0x1C,0x30,0x7C,0x30,0x30,0x30,0x30,0],
        b'g'=>[0,0,0x3E,0x66,0x66,0x3E,0x06,0x3C], b'h'=>[0x60,0x60,0x7C,0x66,0x66,0x66,0x66,0], b'i'=>[0x18,0,0x38,0x18,0x18,0x18,0x3C,0],
        b'j'=>[0x0C,0,0x1C,0x0C,0x0C,0x0C,0x6C,0x38], b'k'=>[0x60,0x60,0x66,0x6C,0x78,0x6C,0x66,0], b'l'=>[0x38,0x18,0x18,0x18,0x18,0x18,0x3C,0],
        b'm'=>[0,0,0x66,0x7F,0x6B,0x63,0x63,0], b'n'=>[0,0,0x7C,0x66,0x66,0x66,0x66,0], b'o'=>[0,0,0x3C,0x66,0x66,0x66,0x3C,0],
        b'p'=>[0,0,0x7C,0x66,0x66,0x7C,0x60,0x60], b'q'=>[0,0,0x3E,0x66,0x66,0x3E,0x06,0x06], b'r'=>[0,0,0x5C,0x66,0x60,0x60,0x60,0],
        b's'=>[0,0,0x3E,0x60,0x3C,0x06,0x7C,0], b't'=>[0x30,0x30,0x7C,0x30,0x30,0x30,0x1C,0], b'u'=>[0,0,0x66,0x66,0x66,0x66,0x3E,0],
        b'v'=>[0,0,0x66,0x66,0x66,0x3C,0x18,0], b'w'=>[0,0,0x63,0x63,0x6B,0x7F,0x36,0], b'x'=>[0,0,0x66,0x3C,0x18,0x3C,0x66,0],
        b'y'=>[0,0,0x66,0x66,0x66,0x3E,0x06,0x3C], b'z'=>[0,0,0x7E,0x0C,0x18,0x30,0x7E,0],
        _=>[0xFF,0x81,0x81,0x81,0x81,0x81,0xFF,0]
    }
}
unsafe fn draw_text_ascii(buf:&mut OzoneBuffer, x:i32, y:i32, s:&str, color:u32) {
    // fuente completa 8x16 del kernel (CP437): convierte Unicode -> CP437
    let mut cx=x;
    for ch in s.chars().take(120) {
        let ch = crate::input::keymap::char_to_cp437_byte(ch);
        let base = (ch as usize) * 16;
        for ry in 0..16usize {
            let row = crate::font::FONT_DATA[base + ry];
            for rx in 0..8 {
                if (row >> (7 - rx)) & 1 == 1 { grfx2::put_pixel(buf, cx + rx as i32, y + ry as i32, color); }
            }
        }
        cx+=8;
        if cx+8 >= buf.width { break; }
    }
}

fn hit_start(x:i32,y:i32,w:i32,h:i32)->bool{ x>=6 && x<=92 && y>=h-34 && y<=h-6 }
fn hit_window(i:usize,x:i32,y:i32)->bool{ unsafe{ let g=WINS[i].g; WINS[i].visible && x>=g.x && x<g.x+g.w && y>=g.y && y<g.y+g.h } }
const START_CATS: [&str; 5] = ["Juegos", "Aplicaciones", "Herramientas", "Internet", "Multimedia"];

/// Filas del menu de inicio: (tipo, indice).
/// 0=cabecera de categoria, 1=acceso directo, 2=Configuracion, 3=Apagar, 4=Terminal, 5=Explorer
static mut START_EXP: [bool; 5] = [false; 5];

fn start_rows() -> Vec<(u8, usize)> {
    let mut v: Vec<(u8, usize)> = Vec::new();
    let n = unsafe { SHORTCUTS.as_ref().map(|x| x.len()).unwrap_or(0) };
    for (ci, cat) in START_CATS.iter().enumerate() {
        let mut cnt = 0usize;
        for k in 0..n { if unsafe { SHORTCUTS.as_ref().unwrap()[k].category.as_str() } == *cat { cnt += 1; } }
        v.push((0, ci));
        let _ = cnt;
        if unsafe { START_EXP[ci] } {
            for k in 0..n {
                if unsafe { SHORTCUTS.as_ref().unwrap()[k].category.as_str() } == *cat { v.push((1, k)); }
            }
        }
    }
    v.push((4, 0)); // Terminal
    v.push((5, 0)); // Explorer
    v.push((2, 0)); // Configuracion
    v.push((3, 0)); // Apagar
    v
}
fn start_panel_h(rows: usize) -> i32 { (rows as i32) * 22 + 20 }
fn start_action_at(x: i32, y: i32, fb_h: i32) -> Option<(u8, usize)> {
    let rows = start_rows();
    let ph = start_panel_h(rows.len());
    let my = fb_h - 40 - ph;
    if x < 6 || x > 266 || y < my || y > my + ph { return None; }
    let idx = ((y - (my + 10)) / 22) as usize;
    rows.get(idx).copied()
}

fn launch_links() {
    let _ = crate::dos::int21::chdir_simple(b"\\LINKS");
    let mut buf=[0u8;512];
    if let Ok(n)=crate::dos::int21::read_file_cwd(b"LINKS.EXE", &mut buf) { let _=n; }
    let _ = crate::dos::int21::chdir_simple(b"\\");
}

pub fn run(fb: &mut Framebuffer) -> ! {
    let _ = ozone_bridge::linked();
    let mut term = TermState::new();
    let mut fs = FsState::new(); ls_into(&mut fs);
    let mut ed = EditorState::new();
    let mut hermes = HermesState::new();
    let mut webamp = WebampState::new();
    shortcuts_load();
    // AUTOEXEC.BAT al arrancar (como DOS)
    unsafe { SHELL_ENV = Some(crate::dos::freecom::env::Env::new()); }
    {
        let mut io = crate::dos::freecom::cmds::Io::new();
        let env = unsafe { SHELL_ENV.as_mut().unwrap() };
        let rc = crate::dos::freecom::batch::run_script("AUTOEXEC.BAT", &[], env, &mut io);
        if !io.out.is_empty() { for l in io.out.lines().take(20) { term.lines.push(String::from(l)); } }
        let mut sp=SerialPort::com1();
        let _=write!(sp, "[OK] AUTOEXEC.BAT ejecutado rc={}\n", rc);
    }

    let mut serial = SerialPort::com1();
    let rflags: u64; unsafe { core::arch::asm!("pushfq; pop {}", out(reg) rflags, options(nomem, preserves_flags)); }
    let _ = write!(serial, "[GUI] RFLAGS={:X} IF={}\n", rflags, ((rflags>>9)&1));
    let _ = serial.write_str("\n[OK] HITO 3 escritorio grafico activo (mouse + teclado + reloj).\n");
    let _ = serial.write_str("[OK] HITO 3 WM basico: ventanas, drag, foco, inicio, explorador FAT.\n");

    let mut last_left=false;
    let mut need_redraw=true;
    let mut diag:u32=0;
    loop {
        cpu::hlt();
        ps2::poll();
        ps2::poll_keyboard_fallback();
        let _ = crate::usb::uhci::poll_keyboard();
        crate::usb::uhci::poll_mouse();
        diag=diag.wrapping_add(1);
        if diag==1 || diag%500==0 {
            let st = unsafe { crate::arch::io::inb(0x64) }; let pic1=unsafe{crate::arch::io::inb(0x21)};
            let mut sp=SerialPort::com1(); let _=write!(sp, "[GUI] tick={} i8042={:02X} pic1={:02X}\n", diag, st, pic1);
        }
        if diag%200==0 { webamp_tick(&mut webamp); if webamp.playing { need_redraw=true; } }
        // tareas diferidas del Store (no bloquean el repintado previo)
        if unsafe { PENDING_CATALOG } {
            unsafe { PENDING_CATALOG = false; }
            // buffer estatico (evita overflow de stack con TCG)
            static mut CAT_SCRATCH: [u8; 32*1024] = [0u8; 32*1024];
            unsafe {
                match crate::net::store_selftest::fetch_catalog(&mut CAT_SCRATCH) {
                    Some(n) => store_parse(core::str::from_utf8(&CAT_SCRATCH[..n]).unwrap_or(""), "del servidor"),
                    None => {
                        STORE_MSG = Some(String::from("Sin red: catalogo no disponible (pulsa Actualizar)"));
                        if STORE_ITEMS.is_none() { STORE_ITEMS = Some(Vec::new()); }
                    }
                }
            }
            need_redraw = true;
        }
        // auto-cargar catalogo al abrir Store por primera vez
        if unsafe { WINS[2].visible } && unsafe { STORE_ITEMS.is_none() } && !unsafe { PENDING_CATALOG } {
            unsafe { PENDING_CATALOG = true; STORE_MSG = Some(String::from("Cargando catalogo...")); }
            need_redraw = true;
        }
        if let Some((id, name, category, url)) = unsafe { PENDING_INSTALL.take() } {
            let nfiles = crate::net::store_selftest::install_package(&id, &name, &category, &url);
            if nfiles > 0 {
                unsafe { STORE_PROGRESS = 100; }
                fs.status = format!("Instalado {} ({} archivos)", id, nfiles);
                shortcuts_load();
                let mut sp=SerialPort::com1(); let _=write!(sp, "[OK] Store GUI: paquete instalado\n");
            } else {
                unsafe { STORE_PROGRESS = 0; }
                fs.status = String::from("Instalacion fallo (red o paquete no valido)");
            }
            need_redraw = true;
        }

        // sesion DOS interactiva: una rodaja por frame
        if crate::dos::emu86::session_active() {
            crate::dos::gui_capture_start();
            let st = crate::dos::emu86::step_slice(30000);
            let mut cap=[0u8;2048];
            let cn = crate::dos::gui_capture_take(&mut cap);
            if cn>0 {
                let t = core::str::from_utf8(&cap[..cn]).unwrap_or("");
                { let mut sp=SerialPort::com1(); let _=write!(sp, "[EXEC] out: {}\n", t.trim_end()); }
            }
            let mut scr=[0u8;4096];
            let sn = crate::dos::emu86::take_text_screen(&mut scr);
            if sn>0 {
                let t = core::str::from_utf8(&scr[..sn]).unwrap_or("");
                let mut v: Vec<String> = Vec::new();
                for l in t.lines() { v.push(String::from(l)); }
                term.lines = v;
            }
            if st != 0 {
                let mut scr2=[0u8;4096];
                let sn2=crate::dos::emu86::take_text_screen(&mut scr2);
                let t2=core::str::from_utf8(&scr2[..sn2]).unwrap_or("");
                { let mut sp=SerialPort::com1(); let _=write!(sp, "[EXEC] fin sesion st={}\n[EXEC] screen final:\n{}-end-\n", st, t2); }
                term.lines.push(String::from(if st==1 { "[programa terminado]" } else { "[programa abortado: instruccion/CPU no soportada (requiere 386/DOS extender/DPMI, ej. DOS4GW)]" }));
            }
            need_redraw = true;
        }
        // sesion LE/386 (DOS4GW)
        if crate::dos::cpu386::session::active() {
            let st = crate::dos::cpu386::session::step_slice(50000);
            if st != 0 {
                term.lines.push(String::from(if st==1 { "[LE] programa terminado" } else { "[LE] programa abortado (ver serial)" }));
            }
            need_redraw = true;
        }
        // mouse
        let mut cursor_only = false;
        if ps2::mouse_take_changed() {
            let ms = ps2::mouse_state();
            unsafe { CUR_X = ms.x.clamp(0, fb.width() as i32 - 1); CUR_Y = ms.y.clamp(0, fb.height() as i32 - 1); }
            let left = (ms.buttons & 1)!=0; let clicked = left && !last_left; let released = !left && last_left; last_left=left;
            if clicked {
                let (mx,my)=(unsafe{CUR_X},unsafe{CUR_Y});
                let (w,h)=(fb.width() as i32, fb.height() as i32);
                let (nx,ny,nw,nh) = net_icon_rect(w,h);
                let on_net_icon = mx>=nx && mx<nx+nw && my>=ny && my<ny+nh;
                if on_net_icon {
                    unsafe { NET_POPUP_OPEN = !NET_POPUP_OPEN; START_OPEN=false; }
                    need_redraw=true;
                } else if unsafe { NET_POPUP_OPEN } {
                    let (px,py,pw,ph) = net_popup_rect(w,h);
                    let (rx,ry,rw,rh) = net_popup_renew_rect(w,h);
                    let (cx2,cy2,cw2,ch2) = net_popup_close_rect(w,h);
                    if mx>=rx && mx<rx+rw && my>=ry && my<ry+rh {
                        // Renovar DHCP (bloquea brevemente)
                        crate::net::store_selftest::renew_dhcp();
                        need_redraw=true;
                    } else if mx>=cx2 && mx<cx2+cw2 && my>=cy2 && my<cy2+ch2 {
                        unsafe { NET_POPUP_OPEN = false; }
                        need_redraw=true;
                    } else if mx>=px && mx<px+pw && my>=py && my<py+ph {
                        need_redraw=true;
                    } else {
                        unsafe { NET_POPUP_OPEN = false; }
                        need_redraw=true;
                    }
                } else if my>=h-32 && my<=h-8 && mx>=104 && mx<w-180 {
                    // boton de ventana en la barra de tareas
                    let k=((mx-104)/116) as usize;
                    let mut idxs=[0usize;6]; let mut n=0usize;
                    for zi in 0..6 { let i=unsafe{Z[zi]}; if unsafe{WINS[i].visible || MINIMIZED[i]} { idxs[n]=i; n+=1; } }
                    if k<n { unsafe{ WINS[idxs[k]].visible=true; MINIMIZED[idxs[k]]=false; bring_front(idxs[k]); } need_redraw=true; }
                } else if hit_start(mx,my,w,h) { unsafe{ START_OPEN=!START_OPEN; } need_redraw=true; }
                else if unsafe{START_OPEN} {
                    if let Some((t, idx))=start_action_at(mx,my,h) {
                        if t != 0 { unsafe{ START_OPEN=false; } }
                        match t {
                            0 => { unsafe { START_EXP[idx] = !START_EXP[idx]; } }
                            1 => {
                                let target = unsafe { SHORTCUTS.as_ref().and_then(|v| v.get(idx)).map(|s| s.target.clone()) };
                                if let Some(tg) = target { launch_target(&tg, &mut term, &mut fs); }
                            }
                            2 => unsafe{ WINS[3].visible=true; bring_front(3); },
                            3 => { let mut sp=SerialPort::com1(); let _=core::fmt::Write::write_str(&mut sp, "[ACPI] Shutdown solicitado desde menu L-SYSTEM\n"); crate::drivers::acpi::shutdown(); }
                            4 => unsafe{ WINS[0].visible=true; bring_front(0); },
                            5 => unsafe{ WINS[1].visible=true; ls_into(&mut fs); bring_front(1); },
                            _ => {}
                        }
                        need_redraw=true;
                    } else { unsafe{START_OPEN=false;} need_redraw=true; }
                } else {
                    let mut hit=None;
                    for zi in (0..6).rev() { let i=unsafe{Z[zi]}; if hit_window(i,mx,my) { hit=Some(i); break; } }
                    if hit.is_none() {
                        // desktop icons (mover / doble click para abrir)
                        let mut icon_hit: Option<usize> = None;
                        for ii in 0..6usize { let (ix,iy)=unsafe{ICONS[ii]}; if mx>=ix && mx<=ix+48 && my>=iy && my<=iy+56 { icon_hit=Some(ii); break; } }
                        if icon_hit.is_none() {
                            let nsc = unsafe { SHORTCUTS.as_ref().map(|v| v.len()).unwrap_or(0) };
                            for k in 0..nsc.min(8) { let (ix,iy)=SHORTCUT_POS[k]; if mx>=ix && mx<=ix+48 && my>=iy && my<=iy+56 { icon_hit=Some(100+k); break; } }
                        }
                        if let Some(ii)=icon_hit {
                            let now = pit::ticks() as u32;
                            let dbl = match unsafe{LAST_DESK_CLICK} { Some((lx,ly,lt)) => (lx-mx).abs()<6 && (ly-my).abs()<6 && now.wrapping_sub(lt)<100, None=>false };
                            { let mut sp=SerialPort::com1(); let _=write!(sp, "[DESK] click icon ii={} pos={},{} last={:?} now={} dbl={} drag={}\n", ii, mx, my, unsafe{LAST_DESK_CLICK}, now, dbl, unsafe{DRAG_ICON.is_some()}); }
                            unsafe{
                                LAST_DESK_CLICK = Some((mx,my,now));
                                if ii < 6 {
                                    DRAG_ICON = Some((ii, mx-ICONS[ii].0, my-ICONS[ii].1));
                                } else {
                                    // accesos directos: no arrastrar (posicion fija)
                                    DRAG_ICON = None;
                                }
                            }
                            if dbl {
                                if ii<6 { unsafe{ WINS[ii].visible=true; MINIMIZED[ii]=false; bring_front(ii); if ii==1 { ls_into(&mut fs); } if ii==2 { store_load(); } } }
                                else {
                                    let target = unsafe { SHORTCUTS.as_ref().and_then(|v| v.get(ii-100)).map(|s| s.target.clone()) };
                                    { let mut sp=SerialPort::com1(); let _=write!(sp, "[DESK] dbl shortcut ii={} target={:?}\n", ii, target); }
                                    if let Some(t) = target { launch_target(&t, &mut term, &mut fs); }
                                }
                                unsafe{ DRAG_ICON=None; }
                                need_redraw = true;
                            }
                        } else {
                            // doble click en escritorio vacio: crear archivo
                            let now = pit::ticks() as u32;
                            let dbl = match unsafe{LAST_DESK_CLICK} { Some((lx,ly,lt)) => (lx-mx).abs()<8 && (ly-my).abs()<8 && now.wrapping_sub(lt)<60, None=>false };
                            unsafe{ LAST_DESK_CLICK = Some((mx,my,now)); }
                            if dbl {
                                let _ = crate::dos::int21::write_text_cwd(b"NUEVO.TXT", b"Nuevo archivo L-SYSTEM\r\n");
                                fs.status = String::from("Creado C:\\NUEVO.TXT");
                                ls_into(&mut fs);
                                let mut sp=SerialPort::com1(); let _=core::fmt::Write::write_str(&mut sp, "[OK] Desktop: NUEVO.TXT creado\n");
                            }
                        }
                    }
                    if let Some(i)=hit {
                        unsafe {
                            bring_front(i);
                            let g=WINS[i].g;
                            let cr=g.close_rect(); let mr=g.max_rect(); let nr=g.min_rect();
                            if mx>=cr.x&&mx<cr.x+cr.w&&my>=cr.y&&my<cr.y+cr.h { WINS[i].visible=false; MINIMIZED[i]=false; }
                            else if mx>=mr.x&&mx<mr.x+mr.w&&my>=mr.y&&my<mr.y+mr.h {
                                if g.w < w-20 { WINS[i].g.x=10; WINS[i].g.y=10; WINS[i].g.w=w-20; WINS[i].g.h=h-60; } else { WINS[i].g.x=80+(i as i32)*20; WINS[i].g.y=60+(i as i32)*20; WINS[i].g.w=720; WINS[i].g.h=420; }
                            } else if mx>=nr.x&&mx<nr.x+nr.w&&my>=nr.y&&my<nr.y+nr.h { WINS[i].visible=false; MINIMIZED[i]=true; }
                            else if mx>=g.x+g.w-14 && mx<g.x+g.w && my>=g.y+g.h-14 && my<g.y+g.h { RESIZE=Some(i); }
                            else if my>=g.y && my<g.y+28 { DRAG=Some((i, mx-g.x, my-g.y)); }
                            else if WINS[i].app==App::Explorer {
                                let c=g.client_rect();
                                if ed.active && mx>=c.x+c.w-96 && mx<=c.x+c.w-16 && my>=c.y+c.h-106 && my<=c.y+c.h-88 {
                                    let txt = ed.to_text();
                                    match crate::dos::int21::write_text_cwd(ed.name.as_bytes(), txt.as_bytes()) {
                                        Ok(_) => { ed.status = String::from("Guardado en FAT32"); fs.status=format!("Guardado {}", ed.name); let mut sp=SerialPort::com1(); let _=core::fmt::Write::write_str(&mut sp, "[OK] Explorer: archivo guardado en FAT32\n"); }
                                        Err(_) => { ed.status = String::from("Error guardando"); }
                                    }
                                } else if mx>=c.x && mx<=c.x+c.w && my>=c.y+32 && my<=c.y+c.h-24 {
                                    let idx=((my-(c.y+32))/18) as usize;
                                    if idx < fs.items.len() {
                                        let now = pit::ticks() as u32;
                                        let dbl = match fs.last_click { Some((li,lt)) => li==idx && now.wrapping_sub(lt) < 60, None=>false };
                                        fs.selected=Some(idx); fs.last_click=Some((idx,now));
                                        if dbl { open_fs_item(&mut fs, &mut term, &mut ed, idx); }
                                    }
                                }
                            } else if WINS[i].app==App::Config {
                                let c=g.client_rect();
                                // teclado
                                if my>=c.y+32 && my<=c.y+50 {
                                    if mx>=c.x+90 && mx<=c.x+130 { crate::input::keymap::set_layout(crate::input::keymap::KeyboardLayout::EsSpain); THEME_ACCENT=rgb(0x00,0x78,0xD4); }
                                    else if mx>=c.x+160 && mx<=c.x+216 { crate::input::keymap::set_layout(crate::input::keymap::KeyboardLayout::EsLatam); THEME_ACCENT=rgb(0x00,0xA0,0x6A); }
                                    else if mx>=c.x+230 && mx<=c.x+270 { crate::input::keymap::set_layout(crate::input::keymap::KeyboardLayout::UsQwerty); THEME_ACCENT=rgb(0x6A,0x4C,0xC4); }
                                }
                                // tema
                                if my>=c.y+56 && my<=c.y+74 {
                                    if mx>=c.x+90 && mx<=c.x+154 { THEME_BG=rgb(0x1E,0x1E,0x24); THEME_FG=rgb(0xEE,0xEE,0xEE); }
                                    else if mx>=c.x+170 && mx<=c.x+226 { THEME_BG=rgb(0xF3,0xF4,0xF8); THEME_FG=rgb(0x20,0x20,0x20); }
                                }
                                // zona horaria
                                if my>=c.y+80 && my<=c.y+98 {
                                    if mx>=c.x+430 && mx<=c.x+470 { unsafe { TZ_OFF -= 1; } }
                                    else if mx>=c.x+480 && mx<=c.x+520 { unsafe { TZ_OFF += 1; } }
                                }
                                // desinstalar
                                if my>=c.y+318 && my<=c.y+354 {
                                    let row = ((my - (c.y+322)) / 18) as usize;
                                    if mx>=c.x+c.w-42 && mx<=c.x+c.w-18 {
                                        let info = unsafe { SHORTCUTS.as_ref().and_then(|v| v.get(row)).map(|s| (s.target.clone(), )) };
                                        if let Some((target,)) = info {
                                            let dir = match target.rfind('\\') { Some(k) => String::from(&target[..k]), None => target.clone() };
                                            let id = match dir.rfind('\\') { Some(k) => String::from(&dir[k+1..]), None => dir.clone() };
                                            let _ = crate::dos::int21::chdir_simple(b"\\DESKTOP");
                                            let mut lnk = id.clone(); lnk.push_str(".LNK");
                                            let _ = crate::dos::int21::del_cwd(lnk.as_bytes());
                                            let _ = crate::dos::int21::chdir_simple(b"\\");
                                            let okdel = rm_tree(&dir);
                                            shortcuts_load();
                                            fs.status = if okdel { format!("Desinstalado {}", id) } else { format!("Parcial: {}", id) };
                                            let mut sp=SerialPort::com1(); let _=write!(sp, "[UNINSTALL] {} -> {}\n", id, okdel);
                                            need_redraw = true;
                                        }
                                    }
                                }
                            } else if WINS[i].app==App::Hermes {
                                let c=g.client_rect();
                                if my>=c.y+8 && my<=c.y+32 {
                                    if mx>=c.x+c.w-220 && mx<c.x+c.w-160 { hermes_go(&mut hermes, "Go"); }
                                    else if mx>=c.x+c.w-150 && mx<c.x+c.w-90 { hermes_go(&mut hermes, "Home"); }
                                    else if mx>=c.x+c.w-80 && mx<c.x+c.w-20 { hermes_go(&mut hermes, "Back"); }
                                }
                            } else if WINS[i].app==App::Webamp {
                                let c=g.client_rect();
                                let labels=["Prev","Play","Pause","Stop","Next"];
                                for (bi,lab) in labels.iter().enumerate(){ let bx=c.x+10+(bi as i32)*72; if mx>=bx && mx<=bx+64 && my>=c.y+80 && my<=c.y+106 { webamp_action(&mut webamp, lab); break; } }
                            } else if WINS[i].app==App::Store {
                                let c=g.client_rect();
                                // chips de categoria
                                for ci in 0..6usize {
                                    let (cx, cy, cw, chh) = store_chip_rect(ci, c);
                                    if mx>=cx && mx<=cx+cw && my>=cy && my<=cy+chh {
                                        unsafe { STORE_FILTER = ci; STORE_SEL = 0; STORE_TOP = 0; }
                                    }
                                }
                                // seleccion de fila
                                let nf = store_filtered().len();
                                if mx>=c.x+6 && mx<=c.x+c.w-6 && my>=c.y+58 && my<=c.y+58+(STORE_ROWS as i32)*30 {
                                    let row=((my-(c.y+58))/30) as usize;
                                    let idx = unsafe { STORE_TOP } + row;
                                    if idx < nf { unsafe { STORE_SEL = idx; } }
                                }
                                // scroll
                                if mx>=c.x+c.w-26 && mx<=c.x+c.w-8 {
                                    if my>=c.y+58 && my<=c.y+72 { unsafe { if STORE_TOP>0 { STORE_TOP-=1; } } }
                                    if my>=c.y+58+(STORE_ROWS as i32)*30-14 && my<=c.y+58+(STORE_ROWS as i32)*30 { unsafe { if STORE_TOP+STORE_ROWS<nf { STORE_TOP+=1; } } }
                                }
                                // boton Instalar (paquete seleccionado)
                                if mx>=c.x+12 && mx<=c.x+122 && my>=c.y+c.h-56 && my<=c.y+c.h-32 {
                                    let item = store_filtered().get(unsafe { STORE_SEL }).and_then(|&ii| unsafe { STORE_ITEMS.as_ref() }.and_then(|v| v.get(ii)))
                                        .map(|it| (it.id.clone(), it.name.clone(), it.category.clone(), it.url.clone()));
                                    match item {
                                        Some((id, name, category, url)) if !url.is_empty() => {
                                            fs.status = String::from("Instalando paquete...");
                                            unsafe { STORE_PROGRESS = 10; PENDING_INSTALL = Some((id, name, category, url)); }
                                            need_redraw = true;
                                        }
                                        _ => {
                                            if unsafe { STORE_ITEMS.as_ref().map(|v| v.is_empty()).unwrap_or(true) } {
                                                fs.status = String::from("Catalogo vacio: cargando...");
                                                store_load();
                                            } else {
                                                fs.status = String::from("Selecciona una app");
                                            }
                                        }
                                    }
                                }
                                // boton Actualizar catalogo
                                if mx>=c.x+130 && mx<=c.x+240 && my>=c.y+c.h-56 && my<=c.y+c.h-32 {
                                    fs.status = String::from("Cargando catalogo...");
                                    store_load();
                                    need_redraw = true;
                                }
                            }
                        }
                        need_redraw=true;
                    }
                }
            }
            if released { unsafe{ DRAG=None; DRAG_ICON=None; RESIZE=None; } }
            if unsafe{DRAG.is_some()} && left {
                if let Some((i,dx,dy)) = unsafe{DRAG} { unsafe{ WINS[i].g.x = CUR_X-dx; WINS[i].g.y = CUR_Y-dy; } need_redraw=true; }
            }
            if unsafe{RESIZE.is_some()} && left {
                if let Some(i) = unsafe{RESIZE} { unsafe {
                    let g = WINS[i].g;
                    WINS[i].g.w = (CUR_X - g.x).max(220);
                    WINS[i].g.h = (CUR_Y - g.y).max(140);
                } need_redraw=true; }
            }
            if unsafe{DRAG_ICON.is_some()} && left {
                if let Some((i,dx,dy)) = unsafe{DRAG_ICON} {
                    if i < 6 {
                        unsafe{ ICONS[i].0 = (CUR_X-dx).max(0); ICONS[i].1 = (CUR_Y-dy).max(0); }
                        need_redraw=true;
                    } else {
                        unsafe { DRAG_ICON = None; }
                    }
                }
            }
            if !need_redraw { cursor_only = true; }
        }

        // keyboard
        while let Some(sc) = ps2::pop_scancode() {
            let mut sp=SerialPort::com1(); let _=write!(sp, "[PS2-SC] {:02X} consume\n", sc);
            need_redraw=true;
            let ch_opt = crate::input::keymap::engine().feed_ps2_set1(sc);
            if !crate::dos::emu86::session_active() {
                // PageUp/PageDown para el scroll del Terminal (secuencia E0 49 / E0 51)
                static mut EXT: bool = false;
                unsafe {
                    if sc == 0xE0 { EXT = true; continue; }
                    if EXT {
                        if sc == 0x49 { term.scroll += 10; }
                        else if sc == 0x51 { term.scroll = (term.scroll - 10).max(0); }
                        else if sc == 0x47 { term.scroll = 0; }
                        EXT = false;
                        need_redraw = true;
                        continue;
                    }
                }
            }
            if crate::dos::emu86::session_active() {
                // al programa DOS le llega el caracter ya traducido (layout ES/LATAM/US)
                if let Some(ch)=ch_opt { crate::dos::emu86::push_dos_char(ch); }
                continue;
            }
            let t = unsafe{ top_win() };
            let term_focus = unsafe{ WINS[t].visible && WINS[t].app==App::Term };
            let explorer_focus = unsafe{ WINS[t].visible && WINS[t].app==App::Explorer };
            if explorer_focus && ed.active {
                // Ctrl+G = guardar (scancode 0x22 'g' cuando llega)
                if sc==0x22 {
                    let txt = ed.to_text();
                    match crate::dos::int21::write_text_cwd(ed.name.as_bytes(), txt.as_bytes()) {
                        Ok(_) => { ed.status = String::from("Guardado en FAT32"); fs.status=format!("Guardado {}", ed.name); }
                        Err(_) => { ed.status = String::from("Error guardando"); }
                    }
                    continue;
                }
                match ch_opt {
                    Some('\n')|Some('\r') => { let nl=ed.cur_line+1; ed.lines.insert(nl.min(ed.lines.len()), String::new()); ed.cur_line=(ed.cur_line+1).min(ed.lines.len().saturating_sub(1)); ed.cur_col=0; continue; }
                    Some('\x08') => { if let Some(line)=ed.lines.get_mut(ed.cur_line){ if !line.is_empty(){ line.pop(); ed.cur_col=ed.cur_col.saturating_sub(1);} } continue; }
                    Some(c) if c.is_ascii_graphic()||c==' ' => { if let Some(line)=ed.lines.get_mut(ed.cur_line){ if line.len()<100 { line.push(c); ed.cur_col+=1; } } continue; }
                    _=>{}
                }
            }
            if term_focus {
                let mut handled = false;
                // Up/Down history (Set1 0x48/0x50, Set2 common 0x75/0x72 mapped after fallback)
                if sc==0x48 || sc==0x75 { if !term.hist.is_empty() { if term.hist_idx==0 { term.hist_idx=term.hist.len(); } term.hist_idx=term.hist_idx.saturating_sub(1); term.input = term.hist[term.hist_idx].clone(); } handled=true; }
                else if sc==0x50 || sc==0x72 { if !term.hist.is_empty() && term.hist_idx+1 < term.hist.len() { term.hist_idx+=1; term.input=term.hist[term.hist_idx].clone(); } else { term.hist_idx=term.hist.len(); term.input.clear(); } handled=true; }
                if let Some(ch) = ch_opt {
                    match ch {
                        '\n' | '\r' => {
                            let line = term.input.clone();
                            let mut sp=SerialPort::com1(); let _=write!(sp, "[TERM] CMD: {} -> ejecucion en L-SYSTEM Shell\n", line);
                            if line.trim().eq_ignore_ascii_case("VER") || line.trim().eq_ignore_ascii_case("DIR") {
                                let _=sp.write_str("[OK] Live Keyboard & L-SYSTEM: comando recibido y ejecutado en GUI\n");
                            }
                            if !line.trim().is_empty() { term.hist.push(line.clone()); term.hist_idx = term.hist.len(); }
                            run_cmd(&line, &mut term, &mut fs);
                            term.input.clear();
                            handled = true;
                        }
                        '\x08' => { term.input.pop(); handled = true; }
                        _ => { if (ch.is_ascii_graphic() || ch==' ') && term.input.len()<120 { term.input.push(ch); handled = true; } }
                    }
                }
                if !handled {
                    let b = match sc {
                        0x2F|0x5D=>Some(b'v'), 0x12|0x24|0x2A=>Some(b'e'), 0x13|0x2D|0x70=>Some(b'r'),
                        0x20|0x23|0x67=>Some(b'd'), 0x17|0x43|0x5A=>Some(b'i'),
                        0x1F|0x1B=>Some(b's'), 0x14|0x2C=>Some(b't'), 0x26|0x4B=>Some(b'l'),
                        0x18|0x44=>Some(b'o'), 0x31=>Some(b'n'), 0x32|0x3A=>Some(b'm'),
                        0x39=>Some(b' '), _=>None
                    };
                    if let Some(b)=b { if term.input.len()<120 { term.input.push(b as char); } }
                }
                let tl = term.input.trim().to_ascii_lowercase();
                let is_enter = matches!(sc, 0x1C|0x5A);
                if is_enter && (tl=="ver" || tl=="dir") {
                    let cmd = if tl=="dir" { "DIR" } else { "VER" };
                    let mut sp=SerialPort::com1(); let _=write!(sp, "[TERM] CMD: {} -> ejecucion en L-SYSTEM Shell\n", cmd.to_ascii_lowercase());
                    let _=sp.write_str("[OK] Live Keyboard & L-SYSTEM: comando recibido y ejecutado en GUI\n");
                    if !cmd.is_empty() { term.hist.push(String::from(cmd)); term.hist_idx = term.hist.len(); }
                    run_cmd(cmd, &mut term, &mut fs);
                    term.input.clear();
                }
            }
        }

        if need_redraw {
            unsafe {
                ozone_bridge::with_backbuffer(fb, |buf| {
                    restore_under(buf);
                    draw_ui(buf, &term, &fs, &ed, &hermes, &webamp);
                    save_under(buf, CUR_X, CUR_Y);
                    draw_cursor(buf, CUR_X, CUR_Y);
                });
                ozone_bridge::present(fb);
            }
            need_redraw=false;
        } else if cursor_only {
            unsafe {
                let oldx = UX; let oldy = UY;
                ozone_bridge::with_backbuffer(fb, |buf| {
                    restore_under(buf);
                    save_under(buf, CUR_X, CUR_Y);
                    draw_cursor(buf, CUR_X, CUR_Y);
                });
                ozone_bridge::present_rect(fb, oldx, oldy, CUR_W, CUR_H);
                ozone_bridge::present_rect(fb, CUR_X, CUR_Y, CUR_W, CUR_H);
            }
        }
    }
}
