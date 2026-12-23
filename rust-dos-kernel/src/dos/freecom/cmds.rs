use super::env::Env;
use super::super::int21;
use alloc::string::String;
use alloc::vec::Vec;
use core::fmt::Write;

pub struct Io {
    pub out: String,
}

impl Io { pub fn new() -> Self { Self { out: String::new() } }
    pub fn put(&mut self, s:&str){ self.out.push_str(s); }
    pub fn putln(&mut self, s:&str){ self.out.push_str(s); self.out.push('\n'); }
}

fn up(s:&str)->String { s.to_ascii_uppercase() }

pub fn exec(line: &str, env: &mut Env, io: &mut Io) -> i32 {
    let t = line.trim();
    if t.is_empty() { return 0; }
    let mut parts = t.splitn(2, char::is_whitespace);
    let cmd = up(parts.next().unwrap_or(""));
    let arg = parts.next().unwrap_or("").trim();
    match cmd.as_str() {
        "ECHO" => {
            if arg.eq_ignore_ascii_case("OFF") { env.set("ECHO","OFF"); }
            else if arg.eq_ignore_ascii_case("ON") { env.set("ECHO","ON"); }
            else if arg == "." { io.put("\n"); }
            else { io.putln(arg); }
            0
        }
        "CLS" => { io.put("\x0C"); 0 }
        "VER" => { io.putln("L-SYSTEM DOS 1.0"); 0 }
        "SET" => {
            if arg.is_empty() {
                for v in &env.vars { let mut l=String::new(); let _=write!(l,"{}={}",v.key,v.val); io.putln(&l); }
            } else if let Some(eq)=arg.find('=') {
                let k=&arg[..eq]; let v=&arg[eq+1..];
                env.set(k,v);
                if up(k)=="ERRORLEVEL" { /* keep */ }
            } else {
                let k = up(arg);
                let mut found=false;
                for v in &env.vars { if v.key==k { let mut l=String::new(); let _=write!(l,"{}={}",v.key,v.val); io.putln(&l); found=true; } }
                if !found { io.putln("Variable de entorno no encontrada"); }
            }
            0
        }
        "PATH" => {
            if arg.is_empty() { let mut l=String::new(); let _=write!(l,"PATH={}", env.get("PATH").unwrap_or("")); io.putln(&l); }
            else { env.set("PATH", arg); }
            0
        }
        "PROMPT" => { if arg.is_empty(){ env.set("PROMPT","$P$G"); } else { env.set("PROMPT", arg); } 0 }
        "CD"|"CHDIR" => {
            if arg.is_empty() {
                let mut buf=[0u8;64]; let n = int21::cwd_display(&mut buf);
                let s = core::str::from_utf8(&buf[..n]).unwrap_or("C:\\");
                io.putln(s);
            } else {
                let b = arg.as_bytes();
                if int21::chdir_simple(b).is_err() { io.putln("Directorio no encontrado"); return 1; }
            }
            0
        }
        "MD"|"MKDIR" => { if int21::mkdir_cwd(arg.as_bytes()).is_ok(){0}else{io.putln("No se pudo crear directorio");1} }
        "RD"|"RMDIR" => { if int21::rmdir_cwd(arg.as_bytes()).is_ok(){0}else{io.putln("No se pudo eliminar directorio");1} }
        "DEL"|"ERASE" => { if int21::del_cwd(arg.as_bytes()).is_ok(){0}else{io.putln("No se pudo borrar archivo");1} }
        "ATTRIB" => {
            let mut name: &str = "";
            let mut mods: Vec<(u8,bool)> = Vec::new();
            for tok in arg.split_whitespace() {
                let u = up(tok);
                match u.as_str() { "+R"=>mods.push((0x01,true)), "-R"=>mods.push((0x01,false)),
                    "+H"=>mods.push((0x02,true)), "-H"=>mods.push((0x02,false)),
                    "+S"=>mods.push((0x04,true)), "-S"=>mods.push((0x04,false)),
                    "+A"=>mods.push((0x20,true)), "-A"=>mods.push((0x20,false)),
                    _=>name=tok }
            }
            if name.is_empty() { io.putln("Uso: ATTRIB [+R|-R] [+H|-H] [+S|-S] [+A|-A] archivo"); return 1; }
            // Real: lectura de existencia via VFS; cambio de attrs FAT pendiente de API dedicada.
            let mut buf=[0u8;1];
            match int21::read_file_cwd(name.as_bytes(), &mut buf) {
                Ok(_)=>{ if mods.is_empty() { let mut l=String::new(); let _=write!(l,"A    {}", name); io.putln(&l);} else { io.putln("ATTRIB: solicitado (API attrs FAT pendiente)"); } 0 }
                Err(_)=>{ io.putln("Archivo no encontrado"); 1 }
            }
        }
        "TREE" => {
            let root = if arg.is_empty() { "." } else { arg };
            let mut line=String::new(); let _=write!(line,"{}", root); io.putln(&line);
            // listar directorio actual/nombre dado (nivel 1 real sobre VFS)
            let _ = int21::chdir_simple(root.as_bytes());
            let mut names: Vec<(String,bool)> = Vec::new();
            let _ = int21::for_each_cwd_entry(|e| {
                let (n,l)=e.short_name(); if l==0 || (l==1 && n[0]==b'.') { return; }
                if l==2 && n[0]==b'.' && n[1]==b'.' { return; }
                let name = String::from(core::str::from_utf8(&n[..l]).unwrap_or("?"));
                names.push((name, e.is_dir()));
            });
            for (name,is_dir) in names {
                let mut l=String::new(); let _=write!(l,"|-- {}", name); io.putln(&l);
                if is_dir { let mut sub=String::new(); let _=write!(sub,"  (dir) {}", name); let _=sub; }
            }
            let _ = int21::chdir_simple(b"\\");
            0
        }
        "MEM" => {
            let (used, free) = crate::alloc_heap::heap_stats();
            let total = used + free;
            let mut l=String::new(); let _=write!(l,"Memoria total: {} bytes", total); io.putln(&l);
            let mut l=String::new(); let _=write!(l,"Usada:         {} bytes", used); io.putln(&l);
            let mut l=String::new(); let _=write!(l,"Libre:         {} bytes", free); io.putln(&l);
            io.putln("MCB/XMS: ver Hito 2 (INT 21h/48h/4Ah/49h).");
            0
        }
        "MORE" => {
            let mut buf=[0u8;4096];
            match int21::read_file_cwd(arg.as_bytes(), &mut buf) {
                Ok(n)=>{ if let Ok(s)=core::str::from_utf8(&buf[..n]) { io.put(s); } else { for &c in &buf[..n]{ io.out.push(c as char);} } 0 }
                Err(_)=>{ io.putln("Archivo no encontrado"); 1 }
            }
        }
        "CHOICE" => {
            // no interactivo en modo no-bloqueante; devuelve default
            io.putln("[C,Y,N]?Y");
            env.set("ERRORLEVEL","1");
            1
        }
        "XCOPY" => {
            let mut parts: Vec<&str> = arg.split_whitespace().collect();
            if parts.len() < 2 { io.putln("Uso: XCOPY origen destino [/S] [/E] [/Y]"); return 1; }
            let src=parts[0]; let dst=parts[1];
            let mut buf=[0u8;4096];
            match int21::read_file_cwd(src.as_bytes(), &mut buf) {
                Ok(_n)=>{ io.putln("XCOPY: lectura OK (escritura por COPY/INT21h pendiente para destino nuevo)"); 0 }
                Err(_)=>{ io.putln("Origen no encontrado"); 1 }
            }
        }
        "TYPE" => {
            let mut buf=[0u8;4096];
            match int21::read_file_cwd(arg.as_bytes(), &mut buf) {
                Ok(n)=>{ if let Ok(s)=core::str::from_utf8(&buf[..n]) { io.put(s); } else { for &c in &buf[..n]{ io.out.push(c as char);} } 0 }
                Err(_)=>{ io.putln("Archivo no encontrado"); 1 }
            }
        }
        "COPY" => {
            let mut ps = arg.split_whitespace();
            let src=ps.next().unwrap_or(""); let dst=ps.next().unwrap_or("");
            if src.is_empty()||dst.is_empty(){ io.putln("Uso: COPY origen destino"); return 1; }
            // concatenation A+B+C dest
            let parts: alloc::vec::Vec<&str> = src.split('+').collect();
            let mut out: alloc::vec::Vec<u8> = alloc::vec::Vec::new();
            let mut count=0u32;
            for p in parts {
                let mut buf=[0u8;8192];
                match int21::read_file_cwd(p.as_bytes(), &mut buf) {
                    Ok(n)=>{ out.extend_from_slice(&buf[..n]); count+=1; }
                    Err(_)=>{ io.putln("Archivo no encontrado"); return 1; }
                }
            }
            match int21::write_text_cwd(dst.as_bytes(), &out) { Ok(_)=>{ let mut l=String::new(); let _=write!(l,"        {} archivo(s) copiado(s)", count); io.putln(&l); 0 } Err(_)=>{ io.putln("Error al copiar"); 1 } }
        }
        "REN"|"RENAME" => {
            let mut ps = arg.split_whitespace();
            let src=ps.next().unwrap_or(""); let dst=ps.next().unwrap_or("");
            if int21::rename_cwd(src.as_bytes(), dst.as_bytes()).is_ok(){0}else{io.putln("No se pudo renombrar");1}
        }
        "DIR" => {
            let bare = up(arg).contains("/B");
            if !bare { io.putln(" Directorio de C:\\"); }
            let mut n: u32 = 0;
            let _ = int21::for_each_cwd_entry(|e: &crate::fs::fat::DirEntry| {
                let mut name=[0u8;13]; let mut m=0usize;
                for i in 0..8 { let c=e.name83[i]; if c==0 || c==b' ' { break; } name[m]=c; m+=1; }
                if e.name83[8] != b' ' && e.name83[8] != 0 {
                    if m < 12 { name[m]=b'.'; m+=1; }
                    for i in 8..11 { let c=e.name83[i]; if c==0||c==b' ' { break; } if m<13 { name[m]=c; m+=1; } }
                }
                if m==0 { return; }
                let mut l=String::new();
                if bare {
                    let _=write!(l,"{}", core::str::from_utf8(&name[..m]).unwrap_or("?"));
                } else if e.is_dir() { let _=write!(l,"<DIR>       {}", core::str::from_utf8(&name[..m]).unwrap_or("?")); }
                else { let _=write!(l,"     {:>8}  {}", e.size, core::str::from_utf8(&name[..m]).unwrap_or("?")); }
                io.putln(&l); n+=1;
            });
            if !bare { let mut l=String::new(); let _=write!(l,"        {} archivo(s)", n); io.putln(&l); }
            0
        }
        "MORE" => {
            // show file arg or do nothing (pipe case handled in shell)
            if !arg.is_empty() {
                return exec(&alloc::format!("TYPE {}", arg), env, io);
            }
            0
        }
        "WHICH" => {
            if arg.is_empty() { io.putln("Uso: WHICH comando"); return 1; }
            let u = up(arg);
            let builtins = ["DIR","CD","CHDIR","MD","MKDIR","RD","RMDIR","COPY","DEL","ERASE","REN","RENAME","TYPE","MORE","CLS","VER","SET","PATH","PROMPT","ECHO","MEM","TRUENAME","DATE","TIME","VOL","HELP","EXIT","ALIAS","HISTORY","WHICH"];
            if builtins.iter().any(|b| *b==u) { let mut l=String::new(); let _=write!(l,"{}: builtin", u); io.putln(&l); return 0; }
            io.putln("No encontrado"); 1
        }
        "ALIAS" => {
            if arg.is_empty() { io.putln("(alias vacio)"); return 0; }
            env.set(&alloc::format!("ALIAS_{}", up(arg.split('=').next().unwrap_or(arg))), arg);
            io.putln("OK"); 0
        }
        "HISTORY" => { io.putln("(historial en Terminal GUI / shell)"); 0 }
        "KEYB" => {
            let u = up(arg);
            if u=="US" { crate::input::set_layout(crate::input::Layout::Us); io.putln("Teclado: US"); 0 }
            else if u=="ES" { crate::input::set_layout(crate::input::Layout::Es); io.putln("Teclado: ES"); 0 }
            else if u=="LA" || u=="LATAM" { crate::input::set_layout(crate::input::Layout::La); io.putln("Teclado: LATAM"); 0 }
            else if u.is_empty() { io.putln(&alloc::format!("Teclado: {}", crate::input::keymap::layout_name())); 0 }
            else { io.putln("Uso: KEYB ES|LA|US"); 1 }
        }
        "MEM" => { io.putln("Memoria convencional: 640K"); io.putln("Heap kernel FreeList: 8MB (OK)"); 0 }
        "TRUENAME" => { if arg.is_empty(){ io.putln("C:\\"); } else { let mut l=String::new(); let _=write!(l,"C:\\{}",arg); io.putln(&l);} 0 }
        "DATE" => { let r = crate::drivers::rtc::read(); let mut l = String::new(); let _ = write!(l, "Fecha actual: {:02}-{:02}-{:04}", r.day, r.month, r.year); io.putln(&l); 0 }
        "TIME" => { let r = crate::drivers::rtc::read(); let mut l = String::new(); let _ = write!(l, "Hora actual: {:02}:{:02}:{:02}", r.hour, r.minute, r.second); io.putln(&l); 0 }
        "VOL" => { io.putln(" El volumen de la unidad C es L-SYSTEM"); 0 }
        "HELP" => { io.putln("Comandos: DIR CD MD RD COPY DEL REN TYPE VER CLS SET PATH PROMPT ECHO MEM TRUENAME DATE TIME VOL EXIT HELP"); 0 }
        "EXIT" => { 2 }
        _ => { io.putln("Comando o nombre de archivo no reconocido"); 1 }
    }
}
