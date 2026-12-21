//! Parseo de la informacion Multiboot2 que entrega GRUB.

/// Etiqueta de framebuffer (tipo 8) de Multiboot2.
#[derive(Clone, Copy, Debug)]
pub struct FramebufferTag {
    pub addr: u64,
    pub pitch: u32,
    pub width: u32,
    pub height: u32,
    pub bpp: u8,
    /// 0 = indexado, 1 = RGB directo, 2 = texto EGA.
    pub fb_type: u8,
    pub red_pos: u8,
    pub red_size: u8,
    pub green_pos: u8,
    pub green_size: u8,
    pub blue_pos: u8,
    pub blue_size: u8,
}

/// Resumen interpretado de la informacion de arranque.
pub struct BootInfo {
    pub fb: Option<FramebufferTag>,
    pub cmdline: Option<&'static str>,
    /// KiB de RAM disponibles por encima de 1 MiB (segun el mapa de memoria).
    pub mem_upper_kb: u64,
    pub has_mmap: bool,
}

#[inline]
unsafe fn rd_u32(base: *const u8, off: usize) -> u32 {
    core::ptr::read_unaligned(base.add(off) as *const u32)
}

#[inline]
unsafe fn rd_u64(base: *const u8, off: usize) -> u64 {
    core::ptr::read_unaligned(base.add(off) as *const u64)
}

/// Interpreta la estructura Multiboot2 situada en `addr` (identidad mapeada).
///
/// # Safety
/// `addr` debe ser la direccion fisica entregada por el cargador Multiboot2.
pub unsafe fn parse(addr: usize) -> BootInfo {
    let base = addr as *const u8;
    let total_size = rd_u32(base, 0) as usize;

    let mut info = BootInfo {
        fb: None,
        cmdline: None,
        mem_upper_kb: 0,
        has_mmap: false,
    };

    if total_size < 16 || total_size > (1 << 20) {
        return info;
    }

    let mut off = 8usize;
    let mut guard = 0u32;
    while off + 8 <= total_size && guard < 512 {
        guard += 1;
        let tag_type = rd_u32(base, off);
        let tag_size = rd_u32(base, off + 4) as usize;

        if tag_type == 0 {
            break;
        }
        if tag_size < 8 || off + tag_size > total_size {
            break;
        }

        match tag_type {
            // Linea de comandos del cargador
            1 => {
                let bytes =
                    core::slice::from_raw_parts(base.add(off + 8), tag_size - 8);
                let end = bytes.iter().position(|&b| b == 0).unwrap_or(bytes.len());
                if let Ok(s) = core::str::from_utf8(&bytes[..end]) {
                    info.cmdline = Some(s);
                }
            }
            // Mapa de memoria
            6 if tag_size >= 16 => {
                let entry_size = rd_u32(base, off + 8) as usize;
                let entry_version = rd_u32(base, off + 12);
                if entry_size >= 24 {
                    let entries_off = off + 16;
                    let mut max_end: u64 = 0;
                    let mut e = entries_off;
                    while e + entry_size <= off + tag_size {
                        let region_len = rd_u64(base, e + 8);
                        let region_type = rd_u32(base, e + 16);
                        let region_base = rd_u64(base, e);
                        if region_type == 1 && region_len > 0 {
                            let end = region_base.saturating_add(region_len);
                            if end > max_end {
                                max_end = end;
                            }
                        }
                        e += entry_size;
                    }
                    let _ = entry_version;
                    info.mem_upper_kb = (max_end / 1024).saturating_sub(1024);
                    info.has_mmap = true;
                }
            }
            // Framebuffer
            8 if tag_size >= 32 => {
                let fb_type = *base.add(off + 29);
                let mut fb = FramebufferTag {
                    addr: rd_u64(base, off + 8),
                    pitch: rd_u32(base, off + 16),
                    width: rd_u32(base, off + 20),
                    height: rd_u32(base, off + 24),
                    bpp: *base.add(off + 28),
                    fb_type,
                    red_pos: 16,
                    red_size: 8,
                    green_pos: 8,
                    green_size: 8,
                    blue_pos: 0,
                    blue_size: 8,
                };
                // Informacion de color directo RGB (type == 1)
                if fb_type == 1 && tag_size >= 38 {
                    fb.red_pos = *base.add(off + 32);
                    fb.red_size = *base.add(off + 33);
                    fb.green_pos = *base.add(off + 34);
                    fb.green_size = *base.add(off + 35);
                    fb.blue_pos = *base.add(off + 36);
                    fb.blue_size = *base.add(off + 37);
                }
                info.fb = Some(fb);
            }
            _ => {}
        }

        off += (tag_size + 7) & !7;
    }

    info
}


static mut CMDLINE_BUF: [u8; 256] = [0; 256];
static mut CMDLINE_LEN: usize = 0;

pub fn store_cmdline(cmd: &str) {
    unsafe {
        let b = cmd.as_bytes();
        let n = core::cmp::min(b.len(), 255);
        CMDLINE_BUF[..n].copy_from_slice(&b[..n]);
        CMDLINE_LEN = n;
    }
}

pub fn cmdline_has(needle: &[u8]) -> bool {
    unsafe {
        let b = &CMDLINE_BUF[..CMDLINE_LEN];
        if needle.is_empty() || b.len() < needle.len() { return false; }
        let mut i=0; while i+needle.len() <= b.len() { if &b[i..i+needle.len()] == needle { return true; } i+=1; }
        false
    }
}
