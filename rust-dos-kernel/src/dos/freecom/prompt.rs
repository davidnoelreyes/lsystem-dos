use super::env::Env;
use alloc::string::String;

pub fn render(env: &Env) -> String {
    let tmpl = env.get("PROMPT").unwrap_or("$P$G");
    let mut out = String::new();
    let b = tmpl.as_bytes();
    let mut i = 0;
    while i < b.len() {
        let c = b[i] as char;
        if c == '$' && i+1 < b.len() {
            let n = (b[i+1] as char).to_ascii_uppercase();
            match n {
                'P' => out.push_str(env.get("CWD").unwrap_or("C:\\")),
                'G' => out.push('>'),
                'L' => out.push('<'),
                'B' => out.push('|'),
                'Q' => out.push('='),
                'D' => out.push_str("Sat 12-19-2026"),
                'T' => out.push_str("00:00:00"),
                'V' => out.push_str("L-SYSTEM DOS 1.0"),
                'N' => out.push('C'),
                '_' => out.push('\n'),
                '$' => out.push('$'),
                'E' => out.push('\x1B'),
                _ => { out.push('$'); out.push(n); }
            }
            i += 2; continue;
        }
        out.push(c);
        i += 1;
    }
    out
}
