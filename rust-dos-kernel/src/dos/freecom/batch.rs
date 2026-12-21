use super::env::Env;
use super::cmds::{self, Io};
use super::super::int21;
use alloc::string::String;
use alloc::vec::Vec;
use core::fmt::Write;

fn up(s:&str)->String { s.to_ascii_uppercase() }

fn is_label(line:&str, label:&str) -> bool {
    let t=line.trim();
    if !t.starts_with(':') { return false; }
    let name = t[1..].trim();
    name.eq_ignore_ascii_case(label)
}

fn eval_if<'a>(line: &'a str, _env:&Env, last_rc:i32) -> (bool, &'a str) {
    // line starts after IF
    let mut rest = line.trim();
    let mut neg = false;
    if rest.to_ascii_uppercase().starts_with("NOT ") { neg=true; rest = rest[4..].trim_start(); }
    let mut cond = false;
    let ru = up(rest);
    if ru.starts_with("ERRORLEVEL ") {
        let after = rest[11..].trim_start();
        let mut num = String::new();
        for c in after.chars() { if c.is_ascii_digit() { num.push(c);} else { break; } }
        let n: i32 = num.parse().unwrap_or(0);
        cond = last_rc >= n;
        let cmd = after[num.len()..].trim_start();
        if neg { cond = !cond; }
        return (cond, cmd);
    }
    if ru.starts_with("EXIST ") {
        let after = rest[6..].trim_start();
        let mut path = String::new();
        for c in after.chars() { if c.is_whitespace() { break; } path.push(c); }
        cond = int21::read_file_cwd(path.as_bytes(), &mut [0u8;1]).is_ok();
        let cmd = after[path.len()..].trim_start();
        if neg { cond = !cond; }
        return (cond, cmd);
    }
    // "a"=="b"
    if let Some(pos) = rest.find("==") {
        let left = rest[..pos].trim().trim_matches('"');
        let right_rest = rest[pos+2..].trim_start();
        let right = if right_rest.starts_with('"') {
            let r=&right_rest[1..]; if let Some(e)=r.find('"'){ &r[..e] } else { r }
        } else { right_rest.split_whitespace().next().unwrap_or("") };
        cond = left == right;
        let cmd = if right_rest.starts_with('"') {
            let r=&right_rest[1..]; if let Some(e)=r.find('"'){ r[e+1..].trim_start() } else { "" }
        } else { right_rest[right.len()..].trim_start() };
        if neg { cond = !cond; }
        return (cond, cmd);
    }
    (false, "")
}

pub fn run_script(name: &str, args: &[&str], env: &mut Env, io: &mut Io) -> i32 {
    let mut buf = [0u8; 8192];
    let n = match int21::read_file_cwd(name.as_bytes(), &mut buf) { Ok(n)=>n, Err(_)=>{ io.putln("Archivo batch no encontrado"); return 1; } };
    let text = core::str::from_utf8(&buf[..n]).unwrap_or("");
    let lines: Vec<String> = text.lines().map(|l| String::from(l.trim_end_matches('\r'))).collect();
    let mut ip: usize = 0;
    let mut last_rc: i32 = 0;
    let mut echo_on = true;
    let mut depth = 0i32;
    while ip < lines.len() {
        if depth > 200 { io.putln("Batch: demasiadas iteraciones"); return 1; }
        let raw = lines[ip].trim();
        ip += 1;
        if raw.is_empty() { continue; }
        let mut line = env.expand(raw, args);
        let t = String::from(line.trim());
        if t.is_empty() { continue; }
        let tu = up(t.as_str());
        if tu.starts_with('@') {
            let inner = t[1..].trim();
            if up(inner) == "ECHO OFF" { echo_on=false; continue; }
            if up(inner) == "ECHO ON" { echo_on=true; continue; }
            line = String::from(inner);
        }
        let tl = line.trim();
        let tlu = up(tl);
        if tlu.is_empty() { continue; }
        if tlu.starts_with("REM ") || tlu == "REM" || tlu.starts_with("::") { continue; }
        if tlu.starts_with(":") { continue; }
        if tlu == "ECHO OFF" { echo_on=false; continue; }
        if tlu == "ECHO ON" { echo_on=true; continue; }
        if echo_on { io.putln(tl); }
        if tlu.starts_with("GOTO ") {
            let label = tl[5..].trim().trim_start_matches(':');
            if let Some((idx,_)) = lines.iter().enumerate().find(|(_,l)| is_label(l,label)) { ip = idx + 1; depth+=1; continue; }
            io.putln("Etiqueta no encontrada"); return 1;
        }
        if tlu.starts_with("CALL ") {
            let rest = tl[5..].trim();
            let mut p = rest.split_whitespace();
            let script = p.next().unwrap_or("");
            let a: Vec<&str> = p.collect();
            last_rc = run_script(script, &a, env, io);
            env.set("ERRORLEVEL", &alloc::format!("{}", last_rc));
            continue;
        }
        if tlu == "SETLOCAL" { env.set("_SETLOCAL", "1"); continue; }
        if tlu == "ENDLOCAL" { env.set("_SETLOCAL", "0"); continue; }
        if tlu.starts_with("CHOICE") { io.putln("[C] Choice simulado: C"); last_rc=0; env.set("ERRORLEVEL","0"); continue; }
        if tlu.starts_with("SHIFT") { /* simple no-op */ continue; }
        if tlu.starts_with("IF ") {
            let (cond, cmd) = eval_if(&tl[3..], env, last_rc);
            if cond && !cmd.trim().is_empty() {
                let c = cmd.trim();
                let cu = up(c);
                if cu.starts_with("GOTO ") {
                    let label = c[5..].trim().trim_start_matches(':');
                    if let Some((idx,_)) = lines.iter().enumerate().find(|(_,l)| is_label(l,label)) { ip = idx+1; depth+=1; continue; }
                } else {
                    last_rc = exec_line(c, env, io, &lines, &mut ip, args);
                    env.set("ERRORLEVEL", &alloc::format!("{}", last_rc));
                }
            }
            continue;
        }
        if tlu.starts_with("FOR ") {
            // very small FOR %v IN (.. ) DO cmd
            // expect: FOR %%I IN (...) DO command
            if let Some(inpos) = tlu.find(" IN ") {
                let varpart = tl[4..inpos].trim(); // %%I
                let rest2 = &tl[inpos+4..];
                if let Some(lp) = rest2.find('(') {
                    if let Some(rp) = rest2.find(')') {
                        let list = &rest2[lp+1..rp];
                        let after = rest2[rp+1..].trim();
                        let docmd = if up(after).starts_with("DO ") { &after[3..] } else { after };
                        for item in list.split_whitespace() {
                            let mut cmd = String::from(docmd);
                            // replace %%I or %I
                            let vn = varpart.trim_start_matches('%');
                            let pat1 = alloc::format!("%%{}", vn);
                            let pat2 = alloc::format!("%{}", vn);
                            cmd = cmd.replace(&pat1, item).replace(&pat2, item);
                            last_rc = exec_line(&cmd, env, io, &lines, &mut ip, args);
                            env.set("ERRORLEVEL", &alloc::format!("{}", last_rc));
                        }
                    }
                }
            }
            continue;
        }
        last_rc = exec_line(tl, env, io, &lines, &mut ip, args);
        env.set("ERRORLEVEL", &alloc::format!("{}", last_rc));
    }
    last_rc
}

fn exec_line(line:&str, env:&mut Env, io:&mut Io, _lines:&[String], _ip:&mut usize, _args:&[&str]) -> i32 {
    let tl = line.trim();
    let tlu = up(tl);
    if tlu.starts_with("SET ") { return cmds::exec(tl, env, io); }
    if tlu == "SET" || tlu.starts_with("SET=") { return cmds::exec(tl, env, io); }
    if tlu.starts_with("ECHO") || tlu.starts_with("CD") || tlu.starts_with("CHDIR") || tlu.starts_with("DIR")
        || tlu.starts_with("TYPE") || tlu.starts_with("COPY") || tlu.starts_with("DEL") || tlu.starts_with("ERASE")
        || tlu.starts_with("REN") || tlu.starts_with("MD") || tlu.starts_with("MKDIR") || tlu.starts_with("RD") || tlu.starts_with("RMDIR")
        || tlu.starts_with("CLS") || tlu.starts_with("VER") || tlu.starts_with("MEM") || tlu.starts_with("TRUENAME")
        || tlu.starts_with("PATH") || tlu.starts_with("PROMPT") || tlu.starts_with("HELP") || tlu.starts_with("VOL") || tlu.starts_with("DATE") || tlu.starts_with("TIME") || tlu.starts_with("EXIT")
    {
        // handle redirection > and >> basic
        if let Some(pos) = tl.find(">>") {
            let (cmd, file) = (&tl[..pos], tl[pos+2..].trim());
            let mut tmp = Io::new();
            let rc = cmds::exec(cmd.trim(), env, &mut tmp);
            // append
            let mut old=[0u8;8192]; let n = int21::read_file_cwd(file.as_bytes(), &mut old).unwrap_or(0);
            let mut merged = alloc::vec::Vec::new(); merged.extend_from_slice(&old[..n]); merged.extend_from_slice(tmp.out.as_bytes());
            let _ = int21::write_text_cwd(file.as_bytes(), &merged);
            return rc;
        }
        if let Some(pos) = tl.find('>') {
            let (cmd, file) = (&tl[..pos], tl[pos+1..].trim());
            let mut tmp = Io::new();
            let rc = cmds::exec(cmd.trim(), env, &mut tmp);
            let _ = int21::write_text_cwd(file.as_bytes(), tmp.out.as_bytes());
            return rc;
        }
        return cmds::exec(tl, env, io);
    }
    // external / unknown
    return cmds::exec(tl, env, io);
}
