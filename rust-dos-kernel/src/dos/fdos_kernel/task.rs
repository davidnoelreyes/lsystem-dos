use super::structs::{Psp, ExecParamBlock};
use super::memmgr;
use super::ioctl;
use alloc::vec::Vec;
use core::fmt::Write;
use crate::arch::serial::SerialPort;

static mut CURRENT_PSP: u16 = 0;

#[repr(C, packed)]
#[derive(Clone, Copy, Default)]
pub struct MzHeader {
    pub e_magic: u16,      // "MZ"
    pub e_cblp: u16,
    pub e_cp: u16,
    pub e_crlc: u16,
    pub e_cparhdr: u16,
    pub e_minalloc: u16,
    pub e_maxalloc: u16,
    pub e_ss: u16,
    pub e_sp: u16,
    pub e_csum: u16,
    pub e_ip: u16,
    pub e_cs: u16,
    pub e_lfarlc: u16,
    pub e_ovno: u16,
}

pub fn get_psp() -> u16 { unsafe { CURRENT_PSP } }
pub fn set_psp(psp: u16) { unsafe { CURRENT_PSP = psp; ioctl::set_current_psp(psp); } }

static mut SHADOW_PSP: Psp = Psp { int20:[0xCD,0x20],next_seg:0,reserved1:0,far_call:0x9A,cpm_entry:0,int22_term:0,int23_ctrlc:0,int24_criterr:0,parent_psp:0,jft:[0xFF;20],env_seg:0,stack_ptr:0,jft_size:20,jft_ptr:0,prev_psp:0xFFFFFFFF,reserved2:[0;20],dos_version:0x0005,fcb1:[0;16],fcb2:[0;20],cmdtail_len:0,cmdtail:[b' ';127] };

pub fn create_psp(_seg: u16, parent: u16, env: u16, cmd: &[u8]) {
    let psp = Psp::new(parent, env, cmd);
    unsafe { SHADOW_PSP = psp; }
}

pub fn parse_mz(image: &[u8]) -> Option<MzHeader> {
    if image.len() < 28 { return None; }
    let magic = u16::from_le_bytes([image[0], image[1]]);
    if magic != 0x5A4D && magic != 0x4D5A { return None; }
    Some(MzHeader {
        e_magic: magic,
        e_cblp: u16::from_le_bytes([image[2],image[3]]),
        e_cp: u16::from_le_bytes([image[4],image[5]]),
        e_crlc: u16::from_le_bytes([image[6],image[7]]),
        e_cparhdr: u16::from_le_bytes([image[8],image[9]]),
        e_minalloc: u16::from_le_bytes([image[10],image[11]]),
        e_maxalloc: u16::from_le_bytes([image[12],image[13]]),
        e_ss: u16::from_le_bytes([image[14],image[15]]),
        e_sp: u16::from_le_bytes([image[16],image[17]]),
        e_csum: u16::from_le_bytes([image[18],image[19]]),
        e_ip: u16::from_le_bytes([image[20],image[21]]),
        e_cs: u16::from_le_bytes([image[22],image[23]]),
        e_lfarlc: u16::from_le_bytes([image[24],image[25]]),
        e_ovno: u16::from_le_bytes([image[26],image[27]]),
    })
}

pub fn mz_load_image(image: &[u8], load_seg: u16) -> Option<(u16,u16,u16,u16)> {
    let h = parse_mz(image)?;
    let hdr_paras = h.e_cparhdr as usize;
    let hdr_bytes = hdr_paras * 16;
    if hdr_bytes > image.len() { return None; }
    let mut load: Vec<u8> = image[hdr_bytes..].to_vec();
    // Apply relocations
    let reloc_off = h.e_lfarlc as usize;
    let count = h.e_crlc as usize;
    for i in 0..count {
        let off = reloc_off + i*4;
        if off+4 > image.len() { break; }
        let r_off = u16::from_le_bytes([image[off], image[off+1]]) as usize;
        let r_seg = u16::from_le_bytes([image[off+2], image[off+3]]) as usize;
        let phys = r_seg * 16 + r_off;
        if phys + 2 <= load.len() {
            let val = u16::from_le_bytes([load[phys], load[phys+1]]);
            let reloc = val.wrapping_add(load_seg);
            let b = reloc.to_le_bytes();
            load[phys] = b[0]; load[phys+1] = b[1];
        }
    }
    // In a real system we'd copy to load_seg<<4. Here we keep image prepared (flat model) and return regs.
    let cs = h.e_cs.wrapping_add(load_seg);
    let ip = h.e_ip;
    let ss = h.e_ss.wrapping_add(load_seg);
    let sp = h.e_sp;
    let _ = load; // prepared
    Some((cs,ip,ss,sp))
}

/// Simulated EXEC (4Bh): creates PSP, sets current PSP, records return code.
/// Real .COM/.EXE loading hooks into existing DOS/emu86/djgpp_pm paths.
pub fn exec_load_and_execute(name: &[u8], cmd: &[u8]) -> Result<u16, u16> {
    let seg = memmgr::alloc_paras(0x100, 0x0000).ok_or(8u16)?;
    let parent = get_psp();
    create_psp(seg, parent, 0, cmd);
    set_psp(seg);
    let _ = name;
    ioctl::set_errorlevel(0, 0);
    // "terminate" simulated child
    set_psp(parent);
    memmgr::free_seg(seg);
    Ok(0)
}

pub fn terminate(code: u8) {
    ioctl::set_errorlevel(code, 0);
}

pub fn get_return_code() -> u16 {
    ioctl::get_errorlevel()
}

pub fn selftest() -> bool {
    ioctl::init();
    set_psp(0x1000);
    // MZ parser test (synthetic MZ)
    let mut mz = [0u8; 64];
    mz[0]=b'M'; mz[1]=b'Z';
    mz[8]=4; // header paras = 64 bytes
    mz[20]=0x10; mz[21]=0x00; // ip
    mz[22]=0x00; mz[23]=0x00; // cs
    mz[14]=0x10; mz[15]=0x00; // ss
    mz[16]=0xFF; mz[17]=0x01; // sp
    let parsed = parse_mz(&mz).is_some();
    let regs = mz_load_image(&mz, 0x2000);
    let mz_ok = parsed && regs.map(|(cs,ip,ss,sp)| cs==0x2000 && ip==0x10 && ss==0x2010 && sp==0x01FF).unwrap_or(false);

    let r = exec_load_and_execute(b"TEST.COM", b" /X").is_ok();
    terminate(0x42);
    let el = get_return_code();
    mz_ok && r && (el & 0xFF) == 0x42
}
