use super::structs::{SftEntry, Sda};
use core::fmt::Write;
use crate::arch::serial::SerialPort;

static mut JFT: [u8; 32] = [0xFF; 32];
static mut SFT: [SftEntry; 16] = [SftEntry {
    handles:0,mode:0,attr:0,flags:0,dpb:0,start_cluster:0,time:0,date:0,size:0,pos:0,rel_cluster:0,abs_cluster:0,dir_sector:0,dir_ent:0,name:[0;11]
}; 16];
static mut SDA: Sda = Sda { current_psp:0, errorlevel:0, max_files:16, sft_ptr:0, cds_ptr:0, dta_ptr:0 };

pub fn init() {
    unsafe {
        for x in JFT.iter_mut() { *x = 0xFF; }
        // 0=CON in,1=CON out,2=CON err,3=AUX,4=PRN
        JFT[0]=0; JFT[1]=1; JFT[2]=2;
        SFT[0].handles=1; SFT[0].mode=0; SFT[0].attr=0x80; SFT[0].flags=0x8003; // CON char dev
        SFT[1].handles=1; SFT[1].mode=1; SFT[1].attr=0x80; SFT[1].flags=0x8003;
        SFT[2].handles=1; SFT[2].mode=2; SFT[2].attr=0x80; SFT[2].flags=0x8003;
        SDA.current_psp = 0;
        SDA.errorlevel = 0;
    }
}

pub fn sda_ptr() -> *const Sda { unsafe { &SDA as *const Sda } }
pub fn set_errorlevel(code: u8, reason: u8) { unsafe { SDA.errorlevel = (code as u16) | ((reason as u16) << 8); } }
pub fn get_errorlevel() -> u16 { unsafe { SDA.errorlevel } }
pub fn set_current_psp(psp: u16) { unsafe { SDA.current_psp = psp; } }
pub fn get_current_psp() -> u16 { unsafe { SDA.current_psp } }

pub fn ioctl_get_info(handle: u8) -> Result<u16, u16> {
    let h = handle as usize;
    unsafe {
        if h >= JFT.len() { return Err(6); }
        let s = JFT[h];
        if s == 0xFF { return Err(6); }
        let ent = &SFT[s as usize];
        if (ent.attr & 0x80) != 0 {
            // char device
            Ok(ent.flags | 0x0080)
        } else {
            // file
            Ok((ent.start_cluster & 0x3FFF) as u16)
        }
    }
}

pub fn dup(handle: u8) -> Result<u8, u16> {
    unsafe {
        let h = handle as usize;
        if h >= JFT.len() || JFT[h] == 0xFF { return Err(6); }
        for i in 0..JFT.len() {
            if JFT[i] == 0xFF { JFT[i] = JFT[h]; SFT[JFT[h] as usize].handles += 1; return Ok(i as u8); }
        }
        Err(4)
    }
}

pub fn dup2(old: u8, new: u8) -> Result<(), u16> {
    unsafe {
        let o = old as usize; let n = new as usize;
        if o >= JFT.len() || n >= JFT.len() || JFT[o] == 0xFF { return Err(6); }
        if JFT[n] != 0xFF { // close existing
            let s = JFT[n] as usize;
            if SFT[s].handles > 0 { SFT[s].handles -= 1; }
        }
        JFT[n] = JFT[o];
        SFT[JFT[o] as usize].handles += 1;
        Ok(())
    }
}

pub fn selftest() -> bool {
    init();
    let con = ioctl_get_info(0).unwrap_or(0);
    let is_char = (con & 0x80) != 0;
    let d = dup(1).unwrap_or(0xFF);
    let ok_dup2 = dup2(1, 5).is_ok();
    let sda = sda_ptr() as usize;
    set_errorlevel(7, 0);
    let el = get_errorlevel();
    is_char && d != 0xFF && ok_dup2 && sda != 0 && (el & 0xFF) == 7
}
