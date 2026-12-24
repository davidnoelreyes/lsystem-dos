//! Selftest App Store: descarga catalogo + paquete ZIP y lo instala en VFS.
use core::fmt::Write;

/// Store real en la LAN (IP del host que sirve store-server).
pub const STORE_IP: [u8;4] = [192,168,100,173];
pub const STORE_PORT: u16 = 8080;

pub fn run() {
    let mut s = crate::arch::serial::SerialPort::com1();
    // Solo si hay alguna NIC activa (e1000, rtl8139 o virtio)
    let has = unsafe { crate::net::e1000::global_mut().is_some() || crate::net::pktdrv::active_kind() != 0 };
    if !has { let _ = writeln!(s, "[INFO] App Store: sin NIC activa, omitido"); return; }

    // Descargar catalog.json desde 10.0.2.2:18081 (hostfwd) o 8080
    let mut buf = [0u8; 32*1024];
    let mut got = None;
    for port in [8080u16, 18081u16] {
        if let Some(n) = super::http::http_get([10,0,2,2], port, "/catalog.json", &mut buf) {
            if n > 10 { got = Some((n, port)); break; }
        }
    }
    let (catalog_n, port, http_catalog) = match got {
        Some((n,p)) => (n,p,true),
        None => {
            // fallback local
            let mut tmp=[0u8;8192];
            let n = crate::dos::read_file_cwd(b"CATALOG.JSO", &mut tmp).ok().or_else(|| crate::dos::read_file_cwd(b"STORE.CFG",&mut tmp).ok()).unwrap_or(0);
            if n>0 { let _=writeln!(s,"[INFO] App Store: catalogo local (fallback)"); }
            (0u16 as usize, 18081u16, false)
        }
    };
    if http_catalog {
        let _ = writeln!(s, "[OK] App Store Repo: catalog.json descargado desde 10.0.2.2:8080 ({} bytes, port {})", catalog_n, port);
    } else {
        let _ = writeln!(s, "[WARN] App Store: no se pudo descargar catalog.json por HTTP");
    }

    // Parsear primera download_url simple (búsqueda de "download_url":"...")
    let mut url = [0u8;128]; let mut url_len=0usize;
    if http_catalog {
        let body = &buf[..catalog_n];
        if let Some(pos) = find_bytes(body, b"\"download_url\": \"") {
            let start = pos + b"\"download_url\": \"".len();
            let mut i=start; while i<body.len() && body[i]!=b'"' && url_len<url.len(){ url[url_len]=body[i]; url_len+=1; i+=1; }
        }
    }
    if url_len == 0 { let def=b"/packages/links2-2.30.zip"; url[..def.len()].copy_from_slice(def); url_len=def.len(); }

    // Descargar ZIP
    static mut ZBUF2: [u8; 2*1024*1024] = [0u8; 2*1024*1024]; let zip = unsafe { &mut *core::ptr::addr_of_mut!(ZBUF2) };
    let url_s = core::str::from_utf8(&url[..url_len]).unwrap_or("/packages/links2-2.30.zip");
    let mut zn = 0usize;
    if http_catalog {
        if let Some(n) = super::http::http_get([10,0,2,2], port, url_s, zip) {
            if n > 30 { zn = n; let _ = writeln!(s, "[OK] App Store: paquete ZIP descargado ({} bytes)", zn); }
        }
    }
    if zn == 0 {
        // fallback: zip pre-cargado en FAT
        if let Ok(n) = crate::dos::int21::read_file_cwd(b"LINKS2.ZIP", zip) {
            zn = n; let _ = writeln!(s, "[INFO] App Store: paquete ZIP local (fallback, {} bytes)", zn);
        }
    }
    if zn == 0 { let _ = writeln!(s, "[WARN] App Store: no se pudo obtener paquete ZIP"); return; }

    // Extraer ZIP (STORE) a C:\APPS\STORE
    let _ = crate::dos::mkdir_cwd(b"APPS");
    let _ = crate::dos::chdir_simple(b"APPS");
    let _ = crate::dos::mkdir_cwd(b"STORE");
    let _ = crate::dos::chdir_simple(b"STORE");
    let files = extract_zip_store(&zip[..zn]);
    let _ = crate::dos::chdir_simple(b"\\");
    if files > 0 {
        // crear acceso directo
        let _ = crate::dos::write_text_cwd(b"STORE.LNK", b"C:\\APPS\\STORE\\README.TXT\r\n");
        let _ = writeln!(s, "[OK] App Store Install: paquete .ZIP extraido e instalado en VFS con acceso directo ({} archivos)", files);
    } else {
        let _ = writeln!(s, "[WARN] App Store: no se pudieron extraer archivos del ZIP");
    }
}

/// Inicializa NIC + DHCP si hace falta.
pub fn ensure_nic() {
    if unsafe { super::pktdrv::active_kind() } == 0 {
        let mut s = crate::arch::serial::SerialPort::com1();
        let _ = writeln!(s, "[INFO] Store GUI: inicializando NIC...");
        super::selftest::run_e1000_dhcp_test();
    }
}

/// Fuerza renovación DHCP (para el popup de red).
pub fn renew_dhcp() {
    let mut s = crate::arch::serial::SerialPort::com1();
    let _ = writeln!(s, "[NET] Renovando DHCP...");
    super::selftest::run_e1000_dhcp_test();
}

/// Descarga catalog.json del servidor del Store.
pub fn fetch_catalog(out: &mut [u8]) -> Option<usize> {
    ensure_nic();
    // reintentar si la descarga llega incompleta (red sin retransmisiones completas)
    for _ in 0..3 {
        if let Some(n) = super::http::http_get(STORE_IP, STORE_PORT, "/catalog.json", out) {
            if n > 10 {
                let mut last = 0u8;
                for &b in out[..n].iter().rev() { if !(b == b' ' || b == b'\n' || b == b'\r' || b == b'\t') { last = b; break; } }
                if last == b'}' { return Some(n); }
            }
        }
    }
    None
}

/// Descarga e instala un paquete `id` por URL en C:\APPS\<ID> y crea el
/// acceso directo C:\DESKTOP\<ID>.LNK (NAME|TARGET). Devuelve archivos extraidos.
pub fn install_package(id: &str, name: &str, category: &str, url: &str) -> usize {
    let mut s = crate::arch::serial::SerialPort::com1();
    let idu = id.to_ascii_uppercase();
    static mut ZBUF: [u8; 20*1024*1024] = [0; 20*1024*1024];
    let zip = unsafe { &mut *core::ptr::addr_of_mut!(ZBUF) };
    let mut zn = match super::http::http_get(STORE_IP, STORE_PORT, url, zip) {
        Some(n) if n > 30 => { let _ = writeln!(s, "[OK] Store GUI: paquete descargado ({} bytes) {}", n, url); n }
        _ => 0,
    };
    if zn == 0 {
        // Store local en la imagen FAT: C:\STORE\<ID>.ZIP
        let lp = alloc::format!("C:\\STORE\\{}.ZIP", idu);
        if let Ok(n) = crate::dos::int21::read_file_path(lp.as_bytes(), zip) {
            if n > 30 { zn = n; let _ = writeln!(s, "[OK] Store GUI: paquete local {} ({} bytes)", lp, n); }
        }
    }
    if zn == 0 { let _ = writeln!(s, "[WARN] Store GUI: sin red ni paquete local para {}", id); return 0; }
    let catfull = if category.is_empty() { alloc::string::String::from("Aplicaciones") } else { category.to_ascii_uppercase() };
    // nombre de directorio 8.3 (el FS trunca a 8 caracteres)
    let catu: alloc::string::String = catfull.chars().take(8).collect();
    // C:\APPS\<CATEGORIA>\<ID>
    let _ = crate::dos::int21::chdir_simple(b"\\");
    let _ = crate::dos::int21::mkdir_cwd(b"APPS");
    let _ = crate::dos::int21::chdir_simple(b"APPS");
    let _ = crate::dos::int21::mkdir_cwd(catu.as_bytes());
    let _ = crate::dos::int21::chdir_simple(catu.as_bytes());
    let _ = crate::dos::int21::mkdir_cwd(idu.as_bytes());
    let _ = crate::dos::int21::chdir_simple(idu.as_bytes());
    let files = extract_zip_store(&zip[..zn]);
    // ejecutable desde APPINFO.INI
    let mut exe = [0u8; 13]; let mut exe_len = 0usize;
    let mut ini = [0u8; 512];
    if let Ok(n) = crate::dos::int21::read_file_cwd(b"APPINFO.INI", &mut ini) {
        if let Some(p) = find_bytes(&ini[..n], b"executable = ") {
            let st = p + b"executable = ".len();
            let mut i = st;
            while i < n && ini[i] != b'\r' && ini[i] != b'\n' && exe_len < 12 { exe[exe_len] = ini[i]; exe_len += 1; i += 1; }
        }
    }
    // acceso directo de escritorio
    if files > 0 && exe_len > 0 {
        let _ = crate::dos::int21::chdir_simple(b"\\");
        let _ = crate::dos::int21::mkdir_cwd(b"DESKTOP");
        let _ = crate::dos::int21::chdir_simple(b"DESKTOP");
        let mut lnk = alloc::format!("{}.LNK", idu);
        let mut target = alloc::format!("C:\\APPS\\{}\\", catu);
        target.push_str(&idu); target.push('\\');
        if exe_len > 4 && &exe[..4] == b"GUI:" {
            // destino especial: lanzar app nativa de la GUI
            target.clear();
            for k in 0..exe_len { target.push(exe[k] as char); }
        } else {
            for k in 0..exe_len { target.push(exe[k] as char); }
        }
        let content = alloc::format!("{}|{}|{}", name, target, catfull);
        let _ = crate::dos::int21::write_text_cwd(lnk.as_bytes(), content.as_bytes());
        lnk.clear();
        let _ = writeln!(s, "[OK] Store GUI: acceso directo C:\\DESKTOP: {}", content);
    }
    let _ = crate::dos::int21::chdir_simple(b"\\");
    let _ = writeln!(s, "[OK] Store GUI: {} archivos instalados en C:\\APPS\\{}\\{}", files, catu, idu);
    files
}

/// Descarga catalog.json + primer paquete por HTTP (10.0.2.2:8080) y lo instala
/// en C:\APPS\STORE. Devuelve el numero de archivos extraidos (0 si falla).
pub fn install_from_network() -> usize {
    let mut s = crate::arch::serial::SerialPort::com1();
    ensure_nic();
    let mut cat = [0u8; 32*1024];
    let cn = match super::http::http_get(STORE_IP, STORE_PORT, "/catalog.json", &mut cat) {
        Some(n) if n > 10 => n,
        _ => { let _ = writeln!(s, "[WARN] Store GUI: sin red (catalog.json)"); return 0; }
    };
    let _ = writeln!(s, "[OK] Store GUI: catalog.json descargado ({} bytes)", cn);
    let body = &cat[..cn];
    let mut url = [0u8; 128]; let mut ul = 0usize;
    if let Some(pos) = find_bytes(body, b"\"download_url\": \"") {
        let start = pos + b"\"download_url\": \"".len();
        let mut i = start;
        while i < body.len() && body[i] != b'"' && ul < url.len() { url[ul] = body[i]; ul += 1; i += 1; }
    }
    if ul == 0 { let d = b"/packages/links2-2.30.zip"; url[..d.len()].copy_from_slice(d); ul = d.len(); }
    let us = core::str::from_utf8(&url[..ul]).unwrap_or("/packages/links2-2.30.zip");
    let mut zip = [0u8; 16384];
    let zn = match super::http::http_get(STORE_IP, STORE_PORT, us, &mut zip) {
        Some(n) if n > 30 => n,
        _ => { let _ = writeln!(s, "[WARN] Store GUI: sin red (paquete)"); return 0; }
    };
    let _ = writeln!(s, "[OK] Store GUI: paquete descargado ({} bytes)", zn);
    let _ = crate::dos::int21::chdir_simple(b"\\");
    let _ = crate::dos::int21::mkdir_cwd(b"APPS");
    let _ = crate::dos::int21::chdir_simple(b"APPS");
    let _ = crate::dos::int21::mkdir_cwd(b"STORE");
    let _ = crate::dos::int21::chdir_simple(b"STORE");
    let files = extract_zip_store(&zip[..zn]);
    if files > 0 { let _ = crate::dos::int21::write_text_cwd(b"STORE.LNK", b"..\\STORE\\README.TXT\r\n"); }
    let _ = crate::dos::int21::chdir_simple(b"\\");
    let _ = writeln!(s, "[OK] Store GUI: {} archivos instalados en C:\\APPS\\STORE", files);
    files
}

fn find_bytes(hay:&[u8], needle:&[u8]) -> Option<usize> {
    if needle.is_empty() || hay.len()<needle.len() { return None; }
    for i in 0..=hay.len()-needle.len() { if &hay[i..i+needle.len()]==needle { return Some(i); } }
    None
}

fn le16(b:&[u8],o:usize)->u16{ u16::from_le_bytes([b[o],b[o+1]]) }
fn le32(b:&[u8],o:usize)->u32{ u32::from_le_bytes([b[o],b[o+1],b[o+2],b[o+3]]) }

pub fn extract_zip_bytes_to_cwd(zip:&[u8]) -> usize { extract_zip_store(zip) }

fn extract_zip_store(zip:&[u8]) -> usize {
    let mut i=0usize; let mut count=0usize;
    while i+30 <= zip.len() {
        let sig = le32(zip,i);
        if sig == 0x04034B50 { // local file header
            let method = le16(zip,i+8);
            let comp = le32(zip,i+18) as usize;
            let uncomp = le32(zip,i+22) as usize;
            let name_len = le16(zip,i+26) as usize;
            let extra_len = le16(zip,i+28) as usize;
            let name_off = i+30;
            let data_off = name_off + name_len + extra_len;
            if data_off + comp > zip.len() || name_off+name_len > zip.len() { break; }
            let name = &zip[name_off..name_off+name_len];
            // skip dirs
            if !(name.last()==Some(&b'/')) {
                if method == 0 && comp == uncomp {
                    // write file (flatten path to 8.3-ish simple name)
                    let mut out_name = [b' '; 11];
                    // take basename
                    let mut base = name;
                    if let Some(pos) = name.iter().rposition(|&c| c==b'/' ) { base = &name[pos+1..]; }
                    let mut bi=0; let mut exti=0; let mut in_ext=false;
                    let mut ext=[b' ';3];
                    for &c in base.iter().take(32) {
                        let c = if c>=b'a'&&c<=b'z' { c-32 } else { c };
                        if c==b'.' { in_ext=true; exti=0; continue; }
                        if !in_ext { if bi<8 && ((c>=b'A'&&c<=b'Z')||(c>=b'0'&&c<=b'9')||c==b'_') { out_name[bi]=c; bi+=1; } }
                        else { if exti<3 && ((c>=b'A'&&c<=b'Z')||(c>=b'0'&&c<=b'9')) { ext[exti]=c; exti+=1; } }
                    }
                    out_name[8..11].copy_from_slice(&ext);
                    if bi==0 { out_name[0]=b'F'; out_name[1]=b'I'; out_name[2]=b'L'; out_name[3]=b'E'; }
                    let data = &zip[data_off..data_off+comp];
                    // nombre ASCII 8.3 real: "NAME.EXT" (no los 11 bytes crudos)
                    let mut ascii = [0u8; 13]; let mut al = 0usize;
                    for k in 0..8 { if out_name[k] != b' ' { ascii[al] = out_name[k]; al += 1; } }
                    let mut has_ext = false;
                    for k in 8..11 { if out_name[k] != b' ' { has_ext = true; } }
                    if has_ext {
                        ascii[al] = b'.'; al += 1;
                        for k in 8..11 { if out_name[k] != b' ' { ascii[al] = out_name[k]; al += 1; } }
                    }
                    if crate::dos::write_text_cwd(&ascii[..al], data).is_ok() { count += 1; }
                }
                // method != 0 (DEFLATE) not supported in this minimal extractor
            }
            i = data_off + comp;
        } else {
            // central dir or end
            break;
        }
    }
    count
}
