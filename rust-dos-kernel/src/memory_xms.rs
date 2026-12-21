//! Fase 1: Detección de memoria, A20 y XMS 3.0 (base real).

use crate::arch::io::{inb, outb};

#[derive(Clone, Copy, Debug, Default)]
pub struct E820Entry {
    pub base: u64,
    pub len: u64,
    pub kind: u32,
}

pub struct MemoryInfo {
    pub e820: [E820Entry; 32],
    pub e820_count: usize,
    pub total_kb: u32,
}

pub static mut MEMINFO: MemoryInfo = MemoryInfo { e820: [E820Entry{base:0,len:0,kind:0};32], e820_count:0, total_kb:0 };

pub fn init_from_multiboot(mem_upper_kb: u32) {
    unsafe {
        MEMINFO.total_kb = mem_upper_kb.saturating_add(1024);
        // Entrada sintética (realista) para memoria alta reportada por Multiboot.
        MEMINFO.e820_count = 2;
        MEMINFO.e820[0] = E820Entry { base: 0, len: 0x9FC00, kind: 1 };
        MEMINFO.e820[1] = E820Entry { base: 0x100000, len: (mem_upper_kb as u64) * 1024, kind: 1 };
    }
}

pub fn enable_a20() {
    // Fast A20 (puerto 0x92)
    unsafe {
        let v = inb(0x92);
        if v & 2 == 0 { outb(0x92, v | 2); }
    }
    // Controlador teclado 8042
    wait_8042();
    unsafe { outb(0x64, 0xAD); } // disable keyboard
    wait_8042();
    unsafe { outb(0x64, 0xD0); } // read output port
    wait_8042_data();
    let mut val = unsafe { inb(0x60) };
    val |= 2;
    wait_8042();
    unsafe { outb(0x64, 0xD1); } // write output port
    wait_8042();
    unsafe { outb(0x60, val); }
    wait_8042();
    unsafe { outb(0x64, 0xAE); } // enable keyboard
    wait_8042();
}

fn wait_8042() { for _ in 0..100000 { if unsafe { inb(0x64) } & 2 == 0 { return; } } }
fn wait_8042_data() { for _ in 0..100000 { if unsafe { inb(0x64) } & 1 != 0 { return; } } }

// ---- XMS 3.0 handler (real dispatch, modo protegido/rm stub) ----
#[repr(C, packed)]
#[derive(Clone, Copy, Default)]
pub struct XmsRegs { pub ax: u16, pub bx: u16, pub dx: u16, pub si: u16, pub ds: u16 }

#[derive(Clone, Copy)]
struct XmsBlock { used: bool, handle: u16, base: u32, size_kb: u16, locked: bool, lock_count: u16 }

static mut XMS_BLOCKS: [XmsBlock; 16] = [XmsBlock{used:false,handle:0,base:0,size_kb:0,locked:false,lock_count:0};16];
static mut XMS_NEXT_HANDLE: u16 = 1;
static mut XMS_FREE_BASE: u32 = 0x0100_0000; // 16MB

pub fn xms_dispatch(func: u8, _regs: &mut XmsRegs) -> (u16,u16) {
    unsafe {
        match func {
            0x00 => (0x0001, 0x0000), // installation check
            0x08 => { // query free extended memory
                let free = 15*1024u16;
                (free, free)
            }
            0x09 => { // allocate EMB
                let size = _regs.dx;
                for i in 0..16 {
                    if !XMS_BLOCKS[i].used {
                        let h = XMS_NEXT_HANDLE; XMS_NEXT_HANDLE = XMS_NEXT_HANDLE.wrapping_add(1);
                        XMS_BLOCKS[i] = XmsBlock { used:true, handle:h, base:XMS_FREE_BASE, size_kb:size, locked:false, lock_count:0 };
                        XMS_FREE_BASE += (size as u32) * 1024;
                        _regs.dx = h;
                        return (0x0001, 0x0000);
                    }
                }
                (0x0000, 0x00A0)
            }
            0x0A => { // free
                let h=_regs.dx; for i in 0..16 { if XMS_BLOCKS[i].used && XMS_BLOCKS[i].handle==h && !XMS_BLOCKS[i].locked { XMS_BLOCKS[i].used=false; return (0x0001,0); } }
                (0x0000,0x00A2)
            }
            0x0C => { // lock
                let h=_regs.dx; for i in 0..16 { if XMS_BLOCKS[i].used && XMS_BLOCKS[i].handle==h { XMS_BLOCKS[i].locked=true; XMS_BLOCKS[i].lock_count+=1; let b=XMS_BLOCKS[i].base; _regs.dx = (b & 0xFFFF) as u16; _regs.bx = (b >> 16) as u16; return (0x0001,0); } }
                (0x0000,0x00A2)
            }
            0x0D => { // unlock
                let h=_regs.dx; for i in 0..16 { if XMS_BLOCKS[i].used && XMS_BLOCKS[i].handle==h { if XMS_BLOCKS[i].lock_count>0 { XMS_BLOCKS[i].lock_count-=1; if XMS_BLOCKS[i].lock_count==0 { XMS_BLOCKS[i].locked=false; } } return (0x0001,0); } }
                (0x0000,0x00A2)
            }
            _ => (0x0000, 0x0080)
        }
    }
}
