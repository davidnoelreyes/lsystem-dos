use alloc::string::String;
use alloc::vec::Vec;

#[derive(Clone)]
pub struct EnvVar { pub key: String, pub val: String }

pub struct Env {
    pub vars: Vec<EnvVar>,
}

impl Env {
    pub fn new() -> Self {
        let mut e = Self { vars: Vec::new() };
        e.set("PATH", "C:\\;C:\\FDOS;C:\\APPS;C:\\TEST");
        e.set("COMSPEC", "C:\\COMMAND.COM");
        e.set("PROMPT", "$P$G");
        e.set("TEMP", "C:\\TMP");
        e.set("TMP", "C:\\TMP");
        e.set("DIRCMD", "");
        e.set("ERRORLEVEL", "0");
        e
    }
    pub fn get(&self, key: &str) -> Option<&str> {
        let up = key.to_ascii_uppercase();
        self.vars.iter().find(|v| v.key == up).map(|v| v.val.as_str())
    }
    pub fn set(&mut self, key: &str, val: &str) {
        let up = key.to_ascii_uppercase();
        if let Some(v) = self.vars.iter_mut().find(|v| v.key == up) { v.val = String::from(val); }
        else { self.vars.push(EnvVar { key: up, val: String::from(val) }); }
    }
    pub fn expand(&self, line: &str, args: &[&str]) -> String {
        let mut out = String::new();
        let bytes = line.as_bytes();
        let mut i = 0;
        while i < bytes.len() {
            if bytes[i] == b'%' {
                // %% -> literal % (batch escape)
                if i+1 < bytes.len() && bytes[i+1] == b'%' {
                    out.push('%');
                    i += 2; continue;
                }
                // %0..%9
                if i+1 < bytes.len() && bytes[i+1] >= b'0' && bytes[i+1] <= b'9' {
                    let idx = (bytes[i+1]-b'0') as usize;
                    if let Some(a) = args.get(idx) { out.push_str(a); }
                    i += 2; continue;
                }
                // %VAR%
                if let Some(end) = line[i+1..].find('%') {
                    let name = &line[i+1..i+1+end];
                    if !name.is_empty() {
                        if let Some(v) = self.get(name) { out.push_str(v); }
                        i = i+1+end+1; continue;
                    }
                }
                // lone %
                out.push('%');
                i += 1; continue;
            }
            out.push(bytes[i] as char);
            i += 1;
        }
        out
    }
}
