//! Terminal en ventana (widget TextBox + salida).
use alloc::string::String;
use alloc::vec::Vec;
use crate::ui::widgets::textbox::TextBox;
use crate::ui::gfx::Rect;

pub struct TerminalApp {
    pub input: TextBox,
    pub lines: Vec<String>,
}
impl TerminalApp {
    pub fn new(r:Rect)->Self{
        let mut t=Self{ input: TextBox::new(Rect::new(r.x+10,r.bottom()-36,r.w-20,28)), lines:Vec::new() };
        t.lines.push(String::from("L-SYSTEM DOS Terminal"));
        t.lines.push(String::from("Escribe HELP para ver comandos."));
        t
    }
    pub fn push_line(&mut self, s:&str){ if self.lines.len()>200 { self.lines.remove(0); } self.lines.push(String::from(s)); }
}

impl TerminalApp {
    pub fn exec_freecom(&mut self, line: &str) {
        let mut env = crate::dos::freecom::env::Env::new();
        let mut io = crate::dos::freecom::cmds::Io::new();
        let _ = crate::dos::freecom::shell::run_line(line, &mut env, &mut io);
        for l in io.out.lines() { self.push_line(l); }
    }
}
