use super::env::Env;
use super::prompt;
use super::batch;
use super::cmds::{self, Io};
use super::super::int21;
use alloc::string::String;
use core::fmt::Write;

static mut HIST_BUF: Option<alloc::vec::Vec<alloc::string::String>> = None;
fn hist() -> &'static mut alloc::vec::Vec<alloc::string::String> {
    unsafe { if HIST_BUF.is_none() { HIST_BUF = Some(alloc::vec::Vec::new()); } HIST_BUF.as_mut().unwrap() }
}
pub fn history_push(line:&str) { let h=hist(); if h.len()>=32 { h.remove(0); } h.push(alloc::string::String::from(line)); }
pub fn history_get(i:usize)->Option<alloc::string::String> { hist().get(i).cloned() }
pub fn history_len()->usize { hist().len() }

pub fn run_line(line:&str, env:&mut Env, io:&mut Io) -> i32 {
    let mut line = env.expand(line.trim(), &[]);
    if line.is_empty() { return 0; }
    history_push(&line);
    // alias expansion
    let first = line.split_whitespace().next().unwrap_or("").to_ascii_uppercase();
    if let Some(a) = env.get(&alloc::format!("ALIAS_{}", first)) {
        // stored as "NAME=expansion"
        if let Some(eq)=a.find('=') { let rest = line[first.len()..].trim_start(); let mut nl = alloc::string::String::from(&a[eq+1..]); if !rest.is_empty(){ nl.push(' '); nl.push_str(rest);} line = nl; }
    }
    // redirection > >> (simple)
    if let Some(pos) = line.find(">>") {
        let (left,right)=line.split_at(pos);
        let fname = right[2..].trim();
        let mut tmp = Io::new();
        let rc = cmds::exec(left.trim(), env, &mut tmp);
        if !fname.is_empty() {
            let mut data = alloc::vec::Vec::new();
            // append: read existing then append
            let mut old=[0u8;4096];
            if let Ok(n)=int21::read_file_cwd(fname.as_bytes(), &mut old) { data.extend_from_slice(&old[..n]); }
            data.extend_from_slice(tmp.out.as_bytes());
            let _ = int21::write_text_cwd(fname.as_bytes(), &data);
        }
        io.put("");
        return rc;
    }
    if let Some(pos) = line.find('>') {
        let (left,right)=line.split_at(pos);
        let fname = right[1..].trim();
        let mut tmp = Io::new();
        let rc = cmds::exec(left.trim(), env, &mut tmp);
        if !fname.is_empty() {
            let _ = int21::write_text_cwd(fname.as_bytes(), tmp.out.as_bytes());
        }
        return rc;
    }
    // pipes: cmd1 | cmd2 | cmd3
    if line.contains('|') {
        let parts: alloc::vec::Vec<&str> = line.split('|').map(|x| x.trim()).filter(|x| !x.is_empty()).collect();
        if parts.len() > 1 {
            let mut input = alloc::string::String::new();
            let mut last_rc = 0i32;
            for (idx, part) in parts.iter().enumerate() {
                let mut tmp = Io::new();
                if idx == 0 {
                    last_rc = cmds::exec(part, env, &mut tmp);
                } else {
                    // provide previous output via temp file for commands that accept filename
                    let _ = int21::write_text_cwd(b"_PIPE.TMP", input.as_bytes());
                    let up = part.to_ascii_uppercase();
                    if up == "MORE" || up.starts_with("MORE ") {
                        io.put(&input);
                        return 0;
                    } else if up.starts_with("SORT") || up.starts_with("FIND") || up.starts_with("TYPE") {
                        let rcmd = alloc::format!("{} _PIPE.TMP", part);
                        last_rc = cmds::exec(&rcmd, env, &mut tmp);
                    } else {
                        // fallback: just run command and ignore piped input
                        last_rc = cmds::exec(part, env, &mut tmp);
                    }
                }
                input = tmp.out.clone();
                if idx == parts.len()-1 { io.put(&input); }
            }
            let _ = int21::del_cwd(b"_PIPE.TMP");
            return last_rc;
        }
    }
    cmds::exec(&line, env, io)
}

pub fn selftest() -> bool {
    let mut env = Env::new();
    let mut io = Io::new();
    // basic commands
    let _ = run_line("VER", &mut env, &mut io);
    let _ = run_line("SET FOO=BAR", &mut env, &mut io);
    let _ = run_line("ECHO %FOO%", &mut env, &mut io);
    let has_bar = io.out.contains("BAR");
    let has_ver = io.out.contains("L-SYSTEM DOS");

    // create test batch
    let script = b"@ECHO OFF\r\nSET X=HELLO\r\nIF EXIST HELLO.COM ECHO FOUND_HELLO\r\nIF \"%X%\"==\"HELLO\" ECHO IF_OK\r\nFOR %%I IN (ONE TWO) DO ECHO ITEM_%%I\r\nECHO DONE>OUT.TXT\r\nECHO APPEND>>OUT.TXT\r\nGOTO END\r\nECHO SHOULD_NOT_SEE\r\n:END\r\nECHO BATCH_END\r\n";
    let _ = int21::write_text_cwd(b"TEST.BAT", script);
    let mut io2 = Io::new();
    let rc = batch::run_script("TEST.BAT", &[], &mut env, &mut io2);
    let ok_batch = io2.out.contains("FOUND_HELLO") && io2.out.contains("IF_OK") && io2.out.contains("ITEM_ONE") && io2.out.contains("ITEM_TWO") && io2.out.contains("BATCH_END") && !io2.out.contains("SHOULD_NOT_SEE");
    // redirection files
    let mut buf=[0u8;256];
    let n = int21::read_file_cwd(b"OUT.TXT", &mut buf).unwrap_or(0);
    let redir_ok = core::str::from_utf8(&buf[..n]).unwrap_or("").contains("DONE");
    // pipe
    let mut io3 = Io::new();
    let _ = run_line("TYPE OUT.TXT | MORE", &mut env, &mut io3);
    let pipe_ok = io3.out.contains("DONE");
    // dir /b
    let mut io4 = Io::new();
    let _ = run_line("DIR /B", &mut env, &mut io4);
    let dirb_ok = io4.out.contains("HELLO");

    // prompt
    let p = prompt::render(&env);
    let prompt_ok = p.contains('>');

    has_bar && has_ver && ok_batch && redir_ok && pipe_ok && dirb_ok && prompt_ok && rc == 0
}
