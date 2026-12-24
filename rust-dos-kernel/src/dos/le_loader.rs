//! Cargador LE (Linear Executable) para DOS4GW/PMODEW (no_std).
//! Carga objetos en memoria lineal y aplica fixups básicos.

use alloc::vec;
use alloc::vec::Vec;
use super::cpu386::exec386::CpuRunner;
use crate::arch::serial::SerialPort;
use core::fmt::Write;

#[derive(Clone, Copy, Debug, Default)]
pub struct LeInfo {
    pub entry_eip: u32,
    pub entry_obj: u32,
    pub obj_count: u32,
    pub obj_table_off: u32,
    pub page_size: u32,
    pub page_map_off: u32,
    pub fixup_page_off: u32,
    pub fixup_rec_off: u32,
    pub fixup_size: u32,
    pub data_pages_off: u32,
    pub hdr_base: usize,
}

#[derive(Clone, Copy, Debug, Default)]
struct LeObject {
    pub virt_size: u32,
    pub reloc_base: u32,
    pub page_count: u32,
    pub page_index: u32,
}

fn u16le(b:&[u8], o:usize)->u16 { if o+2>b.len(){0}else{u16::from_le_bytes([b[o],b[o+1]])} }
fn u32le(b:&[u8], o:usize)->u32 { if o+4>b.len(){0}else{u32::from_le_bytes([b[o],b[o+1],b[o+2],b[o+3]])} }

pub fn load_le(exe: &[u8], r: &mut CpuRunner) -> Option<LeInfo> {
    let mut serial = SerialPort::com1();
    let _ = writeln!(serial, "[LE] load_le: size={} mz={:02X}{:02X}", exe.len(), exe.get(0).copied().unwrap_or(0), exe.get(1).copied().unwrap_or(0));
    if exe.len() < 0x40 || !(exe[0]==b'M' && (exe[1]==b'Z' || exe[1]==0x5A)) { let _ = writeln!(serial, "[LE] no MZ"); return None; }
    let mut le_off = u32le(exe, 0x3C) as usize;
    let mut found = le_off + 0xB0 <= exe.len() && exe[le_off]==b'L' && (exe[le_off+1]==b'E' || exe[le_off+1]==b'X');
    if !found {
        // DOS4GW: el puntero 0x3C no apunta al LE; escanear
        let mut i = 0usize;
        while i + 0xB0 < exe.len() {
            if exe[i]==b'L' && exe[i+1]==b'E' && exe[i+2] == 0 && exe[i+3] == 0 {
                // validar campos básicos
                let obj_count = u32le(exe, i+0x44);
                let page_size = u32le(exe, i+0x28);
                if obj_count > 0 && obj_count < 256 && (page_size == 4096 || page_size == 512) {
                    le_off = i; found = true; break;
                }
            }
            i += 1;
        }
    }
    if !found {
        let mut serial = SerialPort::com1();
        let _ = writeln!(serial, "[LE] no se encontro cabecera LE/LX (le_off_3C={:X} size={})", u32le(exe,0x3C), exe.len());
        return None;
    }
    let info = LeInfo {
        entry_eip: u32le(exe, le_off+0x1C),
        entry_obj: u32le(exe, le_off+0x18),
        obj_count: u32le(exe, le_off+0x44),
        obj_table_off: u32le(exe, le_off+0x40),
        page_size: u32le(exe, le_off+0x28),
        page_map_off: u32le(exe, le_off+0x48),
        fixup_page_off: u32le(exe, le_off+0x68),
        fixup_rec_off: u32le(exe, le_off+0x6C),
        fixup_size: u32le(exe, le_off+0x70),
        data_pages_off: u32le(exe, le_off+0x80),
        hdr_base: le_off,
    };
    let mut serial = SerialPort::com1();
    let _ = writeln!(serial, "[LE] sig={}{} obj_count={} page_size={} entry=obj{}+{:08X}", exe[le_off] as char, exe[le_off+1] as char, info.obj_count, info.page_size, info.entry_obj, info.entry_eip);

    // leer tabla de objetos (cada entrada 24 bytes en LE)
    let mut objects: Vec<LeObject> = Vec::new();
    for i in 0..info.obj_count as usize {
        let o = le_off + info.obj_table_off as usize + i*24;
        if o + 24 > exe.len() { break; }
        objects.push(LeObject {
            virt_size: u32le(exe, o+0),
            reloc_base: u32le(exe, o+4),
            page_count: u32le(exe, o+8),
            page_index: u32le(exe, o+12),
        });
    }
    // cargar páginas de objetos
    let page_size = info.page_size as usize;
    for (oi, obj) in objects.iter().enumerate() {
        let base = obj.reloc_base;
        for p in 0..obj.page_count as usize {
            let page_idx = (obj.page_index as usize).saturating_sub(1) + p; // 1-based
            let src = info.data_pages_off as usize + page_idx * page_size;
            let dst = base as usize + p * page_size;
            if src >= exe.len() { continue; }
            let avail = exe.len().saturating_sub(src).min(page_size);
            for k in 0..avail {
                let da = dst + k;
                if da < r.mem.data.len() { r.mem.data[da] = exe[src + k]; }
            }
        }
        let _ = writeln!(serial, "[LE] obj{} base={:08X} size={:X} pages={}", oi+1, obj.reloc_base, obj.virt_size, obj.page_count);
    }

    // aplicar fixups (LE fixup pages + records) - implementación básica
    // fixup page table: (obj_count+1) entries of u32 offsets into fixup record table
    let fpt = le_off + info.fixup_page_off as usize;
    let frt = le_off + info.fixup_rec_off as usize;
    let total_pages: u32 = objects.iter().map(|o| o.page_count).sum();
    for p in 0..total_pages as usize {
        let off0 = u32le(exe, fpt + p*4);
        let off1 = u32le(exe, fpt + (p+1)*4);
        if off1 < off0 { continue; }
        let mut cur = frt + off0 as usize;
        let end = frt + off1 as usize;
        while cur + 2 <= end && cur + 2 <= exe.len() {
            let src = exe[cur]; let flags = exe[cur+1]; cur += 2;
            // only handle common internal fixups: 32-bit offset, single target
            if src == 0x07 { // 32-bit offset fixup
                let src_off = u16le(exe, cur) as usize; cur += 2;
                let target_obj = if (flags & 0x20) != 0 { u16le(exe, cur) as usize } else { exe[cur] as usize }; cur += if (flags & 0x20) != 0 {2} else {1};
                let target_off = if (flags & 0x10) != 0 { u32le(exe, cur) as usize } else { u16le(exe, cur) as usize }; cur += if (flags & 0x10) != 0 {4} else {2};
                let (page_obj_idx, page_in_obj) = page_to_object(&objects, p);
                if let (Some(poi), Some(tgt)) = (page_obj_idx, objects.get(target_obj.saturating_sub(1))) {
                    let addr = (objects[poi].reloc_base as usize) + page_in_obj * page_size + src_off;
                    let val = tgt.reloc_base.wrapping_add(target_off as u32);
                    if addr + 4 <= r.mem.data.len() {
                        let old = u32::from_le_bytes([r.mem.data[addr],r.mem.data[addr+1],r.mem.data[addr+2],r.mem.data[addr+3]]);
                        let nv = old.wrapping_add(val);
                        r.mem.data[addr..addr+4].copy_from_slice(&nv.to_le_bytes());
                    }
                }
                let _ = flags;
            } else if src == 0x08 { // 32-bit selector fixup
                let _src_off = u16le(exe, cur) as usize; cur += 2;
                let _target_obj = if (flags & 0x20) != 0 { u16le(exe, cur) as usize } else { exe[cur] as usize }; cur += if (flags & 0x20) != 0 {2} else {1};
                // selector fixup: write a selector (we map object index to selector later)
            } else {
                // unknown fixup type: skip conservatively
                break;
            }
        }
    }

    // configurar CPU para entrada en modo protegido plano
    r.cpu.cr0 |= 1; // PE
    r.cpu.gdtr_base = 0x0008_0000; // GDT en memoria lineal
    r.cpu.gdtr_limit = 0x4FF;
    setup_flat_gdt(r);
    // CS = selector 0x08 (code), DS/ES/SS/FS/GS = 0x10 (data)
    r.cpu.set_sreg(1, 0x08, &r.mem); // CS
    r.cpu.set_sreg(3, 0x10, &r.mem); // DS
    r.cpu.set_sreg(0, 0x10, &r.mem); // ES
    r.cpu.set_sreg(2, 0x10, &r.mem); // SS
    r.cpu.set_sreg(4, 0x10, &r.mem); // FS
    r.cpu.set_sreg(5, 0x10, &r.mem); // GS
    let entry_obj = info.entry_obj.saturating_sub(1) as usize;
    let entry_base = objects.get(entry_obj).map(|o| o.reloc_base).unwrap_or(0);
    r.cpu.eip = entry_base.wrapping_add(info.entry_eip);
    r.cpu.esp = 0x0009_F000;
    let _ = writeln!(serial, "[LE] entry linear={:08X} CR0.PE=1", r.cpu.eip);
    Some(info)
}

fn page_to_object(objs: &[LeObject], page_idx: usize) -> (Option<usize>, usize) {
    let mut p = 0usize;
    for (i, o) in objs.iter().enumerate() {
        let cnt = o.page_count as usize;
        if page_idx >= p && page_idx < p + cnt { return (Some(i), page_idx - p); }
        p += cnt;
    }
    (None, 0)
}

fn setup_flat_gdt(r: &mut CpuRunner) {
    // null
    r.mem.write_u32(0x0008_0000, 0);
    r.mem.write_u32(0x0008_0004, 0);
    // 0x08 code flat 32-bit
    r.mem.write_u32(0x0008_0008, 0x0000_FFFF);
    r.mem.write_u32(0x0008_000C, 0x00CF_9A00);
    // 0x10 data flat 32-bit
    r.mem.write_u32(0x0008_0010, 0x0000_FFFF);
    r.mem.write_u32(0x0008_0014, 0x00CF_9200);
}
