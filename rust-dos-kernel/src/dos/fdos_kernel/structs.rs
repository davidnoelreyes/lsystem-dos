#![allow(dead_code)]
#[repr(C, packed)]
#[derive(Clone, Copy)]
pub struct Psp {
    pub int20: [u8; 2],          // CD 20
    pub next_seg: u16,           // mem top paragraph (legacy)
    pub reserved1: u8,
    pub far_call: u8,            // 9A
    pub cpm_entry: u32,          // CPM-style far call
    pub int22_term: u32,
    pub int23_ctrlc: u32,
    pub int24_criterr: u32,
    pub parent_psp: u16,
    pub jft: [u8; 20],
    pub env_seg: u16,
    pub stack_ptr: u32,          // SS:SP on last DOS call
    pub jft_size: u16,
    pub jft_ptr: u32,            // far ptr to JFT
    pub prev_psp: u32,
    pub reserved2: [u8; 20],
    pub dos_version: u16,        // emulate FreeDOS
    pub fcb1: [u8; 16],
    pub fcb2: [u8; 20],
    pub cmdtail_len: u8,
    pub cmdtail: [u8; 127],
}

impl Psp {
    pub fn new(parent: u16, env_seg: u16, cmd: &[u8]) -> Self {
        let mut p = Self {
            int20:[0xCD,0x20], next_seg:0, reserved1:0, far_call:0x9A, cpm_entry:0,
            int22_term:0, int23_ctrlc:0, int24_criterr:0, parent_psp:parent,
            jft:[0xFF;20], env_seg, stack_ptr:0, jft_size:20, jft_ptr:0, prev_psp:0xFFFFFFFF,
            reserved2:[0;20], dos_version:0x0005, fcb1:[0;16], fcb2:[0;20], cmdtail_len:0, cmdtail:[b' ';127],
        };
        // default handles 0,1,2,3,4
        p.jft[0]=0; p.jft[1]=1; p.jft[2]=2; p.jft[3]=3; p.jft[4]=4;
        let n = core::cmp::min(cmd.len(), 126);
        p.cmdtail_len = n as u8;
        p.cmdtail[..n].copy_from_slice(&cmd[..n]);
        p.cmdtail[n] = 0x0D;
        p
    }
}

#[repr(C, packed)]
#[derive(Clone, Copy)]
pub struct Mcb {
    pub sig: u8,        // 'M' or 'Z'
    pub owner_psp: u16, // 0 = free
    pub size_paras: u16,
    pub reserved: [u8; 3],
    pub name: [u8; 8],
}

impl Mcb {
    pub fn is_free(&self) -> bool { self.owner_psp == 0 }
}

#[repr(C, packed)]
#[derive(Clone, Copy, Default)]
pub struct SftEntry {
    pub handles: u16,
    pub mode: u16,
    pub attr: u8,
    pub flags: u16,
    pub dpb: u32,
    pub start_cluster: u16,
    pub time: u16,
    pub date: u16,
    pub size: u32,
    pub pos: u32,
    pub rel_cluster: u16,
    pub abs_cluster: u16,
    pub dir_sector: u32,
    pub dir_ent: u8,
    pub name: [u8; 11],
}

#[repr(C, packed)]
#[derive(Clone, Copy, Default)]
pub struct Dta {
    pub reserved: [u8; 21],
    pub attr: u8,
    pub time: u16,
    pub date: u16,
    pub size: u32,
    pub name: [u8; 13],
}

#[repr(C, packed)]
#[derive(Clone, Copy)]
pub struct CdsEntry {
    pub path: [u8; 67],
    pub flags: u16,
    pub dpb: u32,
    pub start_cluster: u16,
    pub net: u32,
    pub redir: u16,
}

#[repr(C, packed)]
#[derive(Clone, Copy, Default)]
pub struct Sda {
    pub current_psp: u16,
    pub errorlevel: u16, // low=exit code, high=reason
    pub max_files: u16,
    pub sft_ptr: u32,
    pub cds_ptr: u32,
    pub dta_ptr: u32,
}

#[repr(C, packed)]
#[derive(Clone, Copy, Default)]
pub struct ExecParamBlock {
    pub env_seg: u16,
    pub cmd_off: u16,
    pub cmd_seg: u16,
    pub fcb1_off: u16,
    pub fcb1_seg: u16,
    pub fcb2_off: u16,
    pub fcb2_seg: u16,
}

pub const DOSVER_MAJOR: u8 = 7;
pub const DOSVER_MINOR: u8 = 10;
pub const FREEDOS_VERSION: u16 = 0xFD00; // AL=0xFD OEM for FreeDOS
