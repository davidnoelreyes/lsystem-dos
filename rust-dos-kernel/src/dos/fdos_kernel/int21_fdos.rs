use super::{ioctl, task, memmgr, structs};
use core::fmt::Write;
use crate::arch::serial::SerialPort;

/// Minimal FDOS INT21 dispatcher (Rust port base). Returns Some(ax) if handled.
pub fn dispatch(ax: u16, bx: u16, cx: u16, _dx: u16) -> Option<(u16, u16)> {
    let ah = (ax >> 8) as u8;
    let al = (ax & 0xFF) as u8;
    match ah {
        0x30 => Some((((structs::DOSVER_MINOR as u16) << 8) | structs::DOSVER_MAJOR as u16, structs::FREEDOS_VERSION)), // AX=version, BX=OEM
        0x33 if al == 0x06 => Some((0x070A, 0)), // true version 7.10
        0x48 => { // alloc
            match memmgr::alloc_paras(bx, task::get_psp()) { Some(seg)=>Some((seg,0)), None=>Some((0xFFFF,8)) }
        }
        0x49 => { // free
            let ok = memmgr::free_seg(bx); if ok { Some((0,0)) } else { Some((0xFFFF,9)) }
        }
        0x4A => { // resize
            match memmgr::resize_seg(bx, cx) { Ok(_) => Some((bx,0)), Err(max)=>Some((max,8)) }
        }
        0x44 => { // ioctl
            match al {
                0x00 => match ioctl::ioctl_get_info((bx & 0xFF) as u8) { Ok(info)=>Some((info,0)), Err(e)=>Some((0xFFFF,e)) },
                _ => None,
            }
        }
        0x45 => match ioctl::dup((bx & 0xFF) as u8) { Ok(h)=>Some((h as u16,0)), Err(e)=>Some((0xFFFF,e)) },
        0x46 => match ioctl::dup2((bx & 0xFF) as u8, (cx & 0xFF) as u8) { Ok(())=>Some((0,0)), Err(e)=>Some((0xFFFF,e)) },
        0x4B => { // exec
            match al {
                0x00 => match task::exec_load_and_execute(b"", b"") { Ok(rc)=>Some((rc,0)), Err(e)=>Some((0xFFFF,e)) },
                0x01 => Some((0,0)), // load but don't execute (stub)
                _ => None,
            }
        }
        0x4C => { task::terminate(al); Some((0,0)) }
        0x4D => Some((task::get_return_code(), 0)),
        0x50 => { task::set_psp(bx); Some((0,0)) }
        0x51 | 0x62 => Some((task::get_psp(), 0)),
        0x1A => Some((0,0)), // set DTA (tracked by main int21)
        0x2F => Some((0,0)), // get DTA (tracked by main int21)
        0x36 => Some((0xFFFF,0x0001)), // free disk space (stub)
        0x39 | 0x3A | 0x3B => Some((0,0)), // mkdir/rmdir/chdir (delegated)
        0x47 => Some((0,0)), // getcwd
        0x56 => Some((0,0)), // rename
        0x5A => Some((0,0)), // create temp
        0x5D if al == 0x06 => { let p = ioctl::sda_ptr() as u32; Some(((p & 0xFFFF) as u16, ((p>>16) as u16))) }
        _ => None,
    }
}

pub fn selftest() -> bool {
    ioctl::init();
    task::set_psp(0x2000);
    let v = dispatch(0x3000,0,0,0).unwrap();
    let ok_ver = (v.0 & 0xFF) == 7;
    let sda = dispatch(0x5D06,0,0,0).unwrap();
    let ok_sda = (sda.0 as u32 | ((sda.1 as u32) << 16)) != 0;
    let alloc = dispatch(0x4800, 0x20, 0, 0).unwrap();
    let ok_alloc = alloc.0 != 0xFFFF;
    let ioctlv = dispatch(0x4400, 0, 0, 0).unwrap();
    let ok_ioctl = (ioctlv.0 & 0x80) != 0;
    let dup = dispatch(0x4500, 1, 0, 0).unwrap();
    let ok_dup = dup.0 != 0xFFFF;
    let exec = dispatch(0x4B00,0,0,0).unwrap();
    let _ = exec;
    dispatch(0x4C42,0,0,0);
    let rc = dispatch(0x4D00,0,0,0).unwrap();
    ok_ver && ok_sda && ok_alloc && ok_ioctl && ok_dup && (rc.0 & 0xFF) == 0x42
}
