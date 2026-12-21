use super::structs::Mcb;
use core::fmt::Write;
use crate::arch::serial::SerialPort;

const PARA: usize = 16;
const MEM_PARAS: usize = 4096; // 64KB simulated DOS pool
static mut MEM: [u8; MEM_PARAS * PARA] = [0; MEM_PARAS * PARA];
static mut STRATEGY: u8 = 0; // 0=first,1=best,2=last
static mut INITIALIZED: bool = false;

fn mcb(para: usize) -> &'static mut Mcb { unsafe { &mut *(MEM.as_mut_ptr().add(para * PARA) as *mut Mcb) } }
fn rd(para: usize) -> Mcb { *mcb(para) }
fn wr(para: usize, v: Mcb) { *mcb(para) = v; }

pub fn init() {
    unsafe {
        if INITIALIZED { return; }
        let mut z = Mcb { sig: b'Z', owner_psp: 0, size_paras: (MEM_PARAS as u16) - 1, reserved: [0;3], name: *b"FREE    " };
        wr(0, z);
        INITIALIZED = true;
    }
}
pub fn set_strategy(s: u8) { unsafe { STRATEGY = s & 3; } }
pub fn get_strategy() -> u8 { unsafe { STRATEGY } }

fn coalesce() {
    init();
    let mut p: usize = 0;
    loop {
        let cur = rd(p);
        if cur.sig != b'M' && cur.sig != b'Z' { return; }
        if cur.sig == b'Z' { return; }
        let next = p + 1 + (cur.size_paras as usize);
        if next >= MEM_PARAS { return; }
        let n = rd(next);
        if n.sig != b'M' && n.sig != b'Z' { return; }
        if cur.owner_psp == 0 && n.owner_psp == 0 {
            let mut merged = cur;
            merged.size_paras = cur.size_paras + 1 + n.size_paras;
            merged.sig = n.sig;
            wr(p, merged);
            continue;
        }
        p = next;
    }
}

pub fn alloc_paras(want: u16, owner: u16) -> Option<u16> {
    init(); coalesce();
    let mut p: usize = 0;
    let mut cand: Option<usize> = None;
    loop {
        let cur = rd(p);
        if cur.sig != b'M' && cur.sig != b'Z' { break; }
        if cur.owner_psp == 0 && cur.size_paras >= want {
            match unsafe { STRATEGY } {
                0 => { cand = Some(p); break; }
                1 => { if cand.map(|c| rd(c).size_paras > cur.size_paras).unwrap_or(true) { cand = Some(p); } }
                _ => { cand = Some(p); }
            }
        }
        if cur.sig == b'Z' { break; }
        p = p + 1 + (cur.size_paras as usize);
        if p >= MEM_PARAS { break; }
    }
    let c = cand?;
    let mut cur = rd(c);
    let old_sig = cur.sig;
    if cur.size_paras >= want + 2 {
        let rem_para = c + 1 + (want as usize);
        let mut rem = Mcb { sig: old_sig, owner_psp: 0, size_paras: cur.size_paras - want - 1, reserved:[0;3], name:*b"FREE    " };
        cur.sig = b'M';
        cur.size_paras = want;
        cur.owner_psp = owner;
        wr(c, cur);
        wr(rem_para, rem);
    } else {
        cur.owner_psp = owner;
        wr(c, cur);
    }
    Some((c + 1) as u16)
}

pub fn free_seg(seg: u16) -> bool {
    init();
    if seg == 0 { return false; }
    let p = (seg as usize) - 1;
    let mut cur = rd(p);
    if cur.sig != b'M' && cur.sig != b'Z' { return false; }
    cur.owner_psp = 0;
    cur.name = *b"FREE    ";
    wr(p, cur);
    coalesce();
    true
}

pub fn resize_seg(seg: u16, new_paras: u16) -> Result<u16, u16> {
    init(); coalesce();
    let p = (seg as usize) - 1;
    let mut cur = rd(p);
    if cur.sig != b'M' && cur.sig != b'Z' { return Err(0); }
    if new_paras <= cur.size_paras {
        if cur.size_paras >= new_paras + 2 {
            let rem_para = p + 1 + (new_paras as usize);
            let rem = Mcb { sig: cur.sig, owner_psp:0, size_paras: cur.size_paras - new_paras - 1, reserved:[0;3], name:*b"FREE    " };
            cur.size_paras = new_paras;
            cur.sig = b'M';
            wr(p, cur);
            wr(rem_para, rem);
            coalesce();
        } else {
            cur.size_paras = new_paras;
            wr(p, cur);
        }
        return Ok(new_paras);
    }
    // try to grow into next free block
    if cur.sig == b'M' {
        let next = p + 1 + (cur.size_paras as usize);
        if next < MEM_PARAS {
            let n = rd(next);
            if (n.sig == b'M' || n.sig == b'Z') && n.owner_psp == 0 {
                let combined = cur.size_paras + 1 + n.size_paras;
                if combined >= new_paras {
                    cur.sig = n.sig;
                    cur.size_paras = combined;
                    wr(p, cur);
                    return resize_seg(seg, new_paras);
                }
                return Err(combined);
            }
        }
    }
    Err(cur.size_paras)
}

pub fn selftest() -> bool {
    init();
    let a = match alloc_paras(0x100, 0x1234) { Some(v)=>v, None=>return false };
    let b = match alloc_paras(0x80, 0x1234) { Some(v)=>v, None=>return false };
    let ok_free = free_seg(a);
    let c = match alloc_paras(0x40, 0x5678) { Some(v)=>v, None=>return false };
    let resized = resize_seg(b, 0x40).is_ok();
    let _ = free_seg(b);
    let _ = free_seg(c);
    coalesce();
    ok_free && resized && c > 0
}
