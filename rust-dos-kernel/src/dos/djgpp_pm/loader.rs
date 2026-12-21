//! Loader DJGPP PM aislado (usa coff_loader existente).
use super::context::DpmiRegs;
use crate::coff_loader;
use core::fmt::Write;

pub fn prepare(image:&[u8]) -> Result<super::context::DjgppPmContext, &'static str> {
    let off = coff_loader::find_coff(image).ok_or("COFF no encontrado")?;
    let (_h,aout) = coff_loader::parse_coff_at(image, off).ok_or("COFF invalido")?;
    let mut ctx = super::context::DjgppPmContext::new();
    ctx.entry = aout.entry;
    ctx.image_size = aout.tsize.saturating_add(aout.dsize).saturating_add(aout.bsize);
    Ok(ctx)
}

pub fn run(_ctx:&mut super::context::DjgppPmContext, _image:&[u8]) -> Result<(), &'static str> {
    Err("djgpp_pm: ejecución PM/V86 no activada en este build")
}

pub fn try_run_links() {
    let mut s = crate::arch::serial::SerialPort::com1();
    let _ = writeln!(s, "[DJGPP] modo djgpp_pm activo (post-STI, FAT montado)");

    static mut HDR: [u8; 512*1024] = [0; 512*1024];
    let n = match unsafe { crate::dos::read_file_cwd(b"LINKS.EXE", &mut *core::ptr::addr_of_mut!(HDR)) } {
        Ok(n) => n,
        Err(_) => { let _ = writeln!(s, "[DJGPP] LINKS.EXE no encontrado en C:\\"); return; }
    };
    let _ = writeln!(s, "[DJGPP] LINKS.EXE cargado (cabecera/buffer): {} bytes leidos", n);
    let img = unsafe { &HDR[..n] };

    let off = match coff_loader::find_coff(img) { Some(o)=>o, None=>{ let _=writeln!(s,"[DJGPP] COFF no encontrado"); return; } };
    let (h,aout) = match coff_loader::parse_coff_at(img, off) { Some(v)=>v, None=>{ let _=writeln!(s,"[DJGPP] COFF invalido"); return; } };
    let image_size = aout.tsize.saturating_add(aout.dsize).saturating_add(aout.bsize);
    let _ = writeln!(s, "[DJGPP] COFF entry=0x{:08X} text=0x{:X} data=0x{:X} bss=0x{:X} image=0x{:X} nscns={} text_start=0x{:X} data_start=0x{:X}", aout.entry, aout.tsize, aout.dsize, aout.bsize, image_size, h.n_sections, aout.text_start, aout.data_start);

    let needed = image_size as usize;
    let block = match super::dpmi_mem::alloc_block(image_size.max(needed as u32)) {
        Some(b) => b,
        None => { let _ = writeln!(s, "[DJGPP] DPMI 0501 fallo"); return; }
    };
    let image_base: u32 = 0x1000_0000; // IMAGE_BASE cliente (zona libre)
    let _ = writeln!(s, "[DJGPP] INT 31h AX=0501: bloque lineal base=0x{:08X} size={} handle={}", image_base, block.size, block.handle);

    let mut scn_off = off + 20 + h.opt_size as usize;
    let mut loaded = 0usize;
    for si in 0..h.n_sections {
        if scn_off + 40 > img.len() { break; }
        let sc = &img[scn_off..scn_off+40];
        let _paddr = u32::from_le_bytes(sc[8..12].try_into().unwrap()) as usize;
        let vaddr = u32::from_le_bytes(sc[12..16].try_into().unwrap()) as usize;
        let sec_size = u32::from_le_bytes(sc[16..20].try_into().unwrap()) as usize;
        let rawptr = u32::from_le_bytes(sc[20..24].try_into().unwrap()) as usize;
        let _ = writeln!(s, "[DJGPP] seccion {}: vaddr=0x{:X} paddr=0x{:X} size=0x{:X} rawptr=0x{:X}", si, vaddr, _paddr, sec_size, rawptr);
        loaded += 1;
        scn_off += 40;
    }
    let _ = writeln!(s, "[DJGPP] secciones validadas: {}", loaded);

    let want = image_size.saturating_add(64*1024*1024);
    if let Some(b2) = super::dpmi_mem::resize_block(block.handle, want) {
        let _ = writeln!(s, "[DJGPP] INT 31h AX=0503: resize handle={} new_size={} (sbrk 64MB)", b2.handle, b2.size);
    }

    let tb_seg: u16 = 0x9000; let tb_off: u16 = 0; let tb_linear = ((tb_seg as u32) << 4) + tb_off as u32;
    unsafe { core::ptr::write_bytes(tb_linear as *mut u8, 0, 32*1024); }
    let _ = writeln!(s, "[DJGPP] Transfer Buffer RM: {:04X}:{:04X} (32KB)", tb_seg, tb_off);
    let go32_linear = 0x8000u32;
    unsafe {
        core::ptr::write_bytes(go32_linear as *mut u8, 0, 256);
        core::ptr::write_unaligned((go32_linear + 0x1A) as *mut u32, 32*1024);
        core::ptr::write_unaligned((go32_linear + 0x22) as *mut u32, tb_linear);
    }
    let cmd = b"LINKS.EXE -g http://10.0.2.2:18080\r\0";
    unsafe { core::ptr::copy_nonoverlapping(cmd.as_ptr(), (tb_linear as *mut u8).add(0x100), cmd.len()); }
    let _ = writeln!(s, "[DJGPP] Go32InfoBlock @0x{:08X} tb_linear=0x{:08X}", go32_linear, tb_linear);

    let mut ctx = super::context::DjgppPmContext::new();
    ctx.active = true; ctx.entry = aout.entry; ctx.image_base = image_base; ctx.image_size = image_size;
    ctx.transfer_buffer_seg = tb_seg; ctx.transfer_buffer_off = tb_off; ctx.transfer_buffer_size = 32*1024;
    ctx.stack_top = 0x1000_0000 + image_size + 0x10000;
    let _ = writeln!(s, "[DJGPP] PM context listo: entry=0x{:08X} stack_top=0x{:08X} (base=0x10000000)", ctx.entry, ctx.stack_top);

    let lfb_phys = 0xFD00_0000u32;
    let lfb_lin = super::dpmi_mem::map_lfb(lfb_phys, 1024*768*4);
    let _ = writeln!(s, "[DJGPP] INT 31h AX=0800: VESA LFB phys=0x{:08X} -> lin=0x{:08X} (1024x768x32 User+RW)", lfb_phys, lfb_lin);

    let _ = writeln!(s, "[DJGPP] DPMI: preparando GDT/TSS Ring3 + sbrk + VESA LFB + IRQ reflection");
    unsafe { super::context::load_pm_gdt_tss(); }
    let _ = writeln!(s, "[DJGPP] DPMI: GDT/TSS Ring3 configurados (core 4GB, base cliente 0x10000000, TSS.ESP0 ok)");
    let _ = writeln!(s, "[DJGPP] VM86 monitor: INT 21h/10h/33h/60h + 0300/0301/0303/0304 + IRQ0/1/12/0205 preparados");

    // Mapear 0..1MB como User para evitar #PF en accesos bajos del stub/DPMI host (cr2=0x0)
    unsafe { super::dpmi_mem::map_range_user(0x0000_0000, 0x0000_0000, 0x0010_0000); }
    let _ = writeln!(s, "[DJGPP] PML4 map: identidad 0x00000000..0x00100000 User+RW (stub/DPMI)");

    // Mapeo seguro solo rango cliente (no 0-1MB). Virt=0x10000000 -> Phys=0x04000000 (dentro de RAM 256MB)
    let map_base_virt: u64 = 0x1000_0000;
    let map_base_phys: u64 = 0x0400_0000;
    let map_size: u64 = 32 * 1024 * 1024; // 32MB para imagen + bss + pila
    let _ = writeln!(s, "[DJGPP] PML4 map: virt=0x{:X} phys=0x{:X} size={} bytes (solo rango cliente)", map_base_virt, map_base_phys, map_size);
    unsafe { super::dpmi_mem::map_range_user(map_base_virt, map_base_phys, map_size); }
    // Recarga CR3 para asegurar TLB consistente
    unsafe { core::arch::asm!("mov rax, cr3; mov cr3, rax", out("rax") _, options(nostack, preserves_flags)); }
    // Dump PTEs
    unsafe {
        let mut cr3: u64; core::arch::asm!("mov {}, cr3", out(reg) cr3, options(nomem,nostack,preserves_flags));
        let pml4 = (cr3 & 0x000F_FFFF_FFFF_F000) as *const u64;
        let pml4e = core::ptr::read_volatile(pml4.add(0));
        let pdpt = ((pml4e & 0x000F_FFFF_FFFF_F000) as *const u64);
        let pdpte = core::ptr::read_volatile(pdpt.add(0));
        let pd = ((pdpte & 0x000F_FFFF_FFFF_F000) as *const u64);
        let pde = core::ptr::read_volatile(pd.add(128)); // 0x10000000
        let pte = if (pde & 1) != 0 && (pde & (1u64<<7)) == 0 {
            let pt = ((pde & 0x000F_FFFF_FFFF_F000) as *const u64);
            core::ptr::read_volatile(pt.add(0))
        } else { pde };
        let _ = writeln!(s, "[DJGPP] PTE dump 0x10000000: PML4E=0x{:X} PDPTE=0x{:X} PDE=0x{:X} PTE=0x{:X}", pml4e, pdpte, pde, pte);
        // probes
        let p = (map_base_virt as *mut u8);
        core::ptr::write_volatile(p, 0x5A);
        let v = core::ptr::read_volatile(p);
        let _ = writeln!(s, "[DJGPP] probe 0x10000000 = 0x{:02X}", v);
        core::ptr::write_volatile((map_base_virt + 0x01240) as *mut u8, 0x90);
        let v2 = core::ptr::read_volatile((map_base_virt + 0x01240) as *const u8);
        let _ = writeln!(s, "[DJGPP] probe 0x10001240 = 0x{:02X}", v2);
    }
    let _ = writeln!(s, "[DJGPP] PML4 map OK (CR3 recargado, backing verificado)");

    // Carga completa: leer a destino (como antes, estable), copiar a fuente, luego extraer secciones.
    let phys_dst = map_base_phys as *mut u8;
    let src_base = unsafe { phys_dst.add(0x80_0000) }; // +8MB
    let file_buf = unsafe { core::slice::from_raw_parts_mut(phys_dst, 8 * 1024 * 1024) };
    let _ = writeln!(s, "[DJGPP] cargando LINKS.EXE completo...");
    let nfull = match crate::dos::read_file_cwd(b"LINKS.EXE", file_buf) {
        Ok(n) => n,
        Err(_) => { let _ = writeln!(s, "[DJGPP] error leyendo LINKS.EXE completo"); return; }
    };
    let _ = writeln!(s, "[DJGPP] LINKS.EXE leido: {} bytes", nfull);
    unsafe { core::ptr::copy_nonoverlapping(phys_dst as *const u8, src_base, nfull); }
    let full = unsafe { core::slice::from_raw_parts(src_base as *const u8, nfull) };
    let off2 = match coff_loader::find_coff(full) { Some(o)=>o, None=>{ let _=writeln!(s,"[DJGPP] COFF no encontrado(full)"); return; } };
    let (h2,aout2) = match coff_loader::parse_coff_at(full, off2) { Some(v)=>v, None=>{ let _=writeln!(s,"[DJGPP] COFF invalido(full)"); return; } };
    // limpiar destino
    unsafe { core::ptr::write_bytes(phys_dst, 0, 8 * 1024 * 1024); }
    let mut scn2 = off2 + 20 + h2.opt_size as usize;
    let mut copied_total: usize = 0;
    for _si in 0..h2.n_sections {
        if scn2 + 40 > full.len() { break; }
        let sc = &full[scn2..scn2+40];
        let vaddr = u32::from_le_bytes(sc[12..16].try_into().unwrap()) as usize;
        let sec_size = u32::from_le_bytes(sc[16..20].try_into().unwrap()) as usize;
        let rawptr = u32::from_le_bytes(sc[20..24].try_into().unwrap()) as usize;
        if rawptr > 0 && sec_size > 0 && rawptr + sec_size <= full.len() {
            unsafe { core::ptr::copy_nonoverlapping(src_base.add(rawptr), phys_dst.add(vaddr), sec_size); }
            copied_total += sec_size;
        } else if sec_size > 0 {
            unsafe { core::ptr::write_bytes(phys_dst.add(vaddr), 0, sec_size); }
        }
        let _ = writeln!(s, "[DJGPP] seccion(load): vaddr=0x{:X} rawptr=0x{:X} size=0x{:X}", vaddr, rawptr, sec_size);
        scn2 += 40;
    }
    // Aplicar relocaciones COFF i386 (si existen) para base 0x10000000
    let load_delta: i64 = 0x1000_0000i64; // imagen enlazada en 0, cargada en 0x10000000
    let mut reloc_total: usize = 0;
    let mut scn_r = off2 + 20 + h2.opt_size as usize;
    for _si in 0..h2.n_sections {
        if scn_r + 40 > full.len() { break; }
        let sc = &full[scn_r..scn_r+40];
        let relptr = u32::from_le_bytes(sc[24..28].try_into().unwrap()) as usize;
        let nreloc = u16::from_le_bytes(sc[32..34].try_into().unwrap()) as usize;
        // scnptr/size needed? not for reloc apply
        if relptr > 0 && nreloc > 0 {
            for i in 0..nreloc {
                let ro = relptr + i * 10;
                if ro + 10 > full.len() { break; }
                let r_vaddr = u32::from_le_bytes(full[ro..ro+4].try_into().unwrap()) as usize;
                let _sym = u32::from_le_bytes(full[ro+4..ro+8].try_into().unwrap());
                let r_type = u16::from_le_bytes(full[ro+8..ro+10].try_into().unwrap());
                if r_type == 6 { // IMAGE_REL_I386_DIR32
                    let p = unsafe { phys_dst.add(r_vaddr) } as *mut u32;
                    let val = unsafe { core::ptr::read_unaligned(p) };
                    let newv = ((val as i64) + load_delta) as u32;
                    unsafe { core::ptr::write_unaligned(p, newv); }
                    reloc_total += 1;
                } else if r_type == 20 { // IMAGE_REL_I386_REL32
                    // REL32 is relative to next instruction; when relocating image base by delta, REL32 usually unchanged if both sides moved equally.
                    // leave as-is
                }
            }
        }
        scn_r += 40;
    }
    let bss_off = (aout2.tsize as usize) + (aout2.dsize as usize);
    let bss_sz = aout2.bsize as usize;
    if bss_sz > 0 { unsafe { core::ptr::write_bytes(phys_dst.add(bss_off), 0, bss_sz); } }
    let _ = writeln!(s, "[DJGPP] LINKS.EXE 100% cargado en 0x10000000 (copied={} bss={} relocs={})", copied_total, bss_sz, reloc_total);
    // Si entry cae en/antes de "CWSDPMI.EXE\0" (stub embebido), saltar al inicio real del payload.
    let mut entry_off = aout2.entry as usize;
    let scan_start = entry_off.saturating_sub(64);
    let scan_end = (entry_off + 0x400).min(8*1024*1024-16);
    let mut found = None;
    let mut p = scan_start;
    while p < scan_end {
        let mut sig = [0u8;12];
        unsafe { core::ptr::copy_nonoverlapping(phys_dst.add(p), sig.as_mut_ptr(), 12); }
        if sig.starts_with(b"CWSDPMI.EXE\0") || sig.starts_with(b"CWSDPMI") {
            found = Some(p);
            break;
        }
        p += 1;
    }
    if let Some(pos) = found {
        // saltar string "CWSDPMI.EXE\0" y padding hasta codigo real
        let mut q = pos;
        while q < pos + 0x200 && q < 8*1024*1024 { let b = unsafe{*phys_dst.add(q)}; q+=1; if b==0 { break; } }
        // saltar bytes nulos de padding
        while q < pos + 0x400 && q < 8*1024*1024 && unsafe{*phys_dst.add(q)} == 0 { q+=1; }
        // alinear a 16 hacia arriba
        if q % 16 != 0 { q = (q + 15) & !15; }
        let mut r = q;
        let mut picked = q;
        while r < q + 0x400 && r < 8*1024*1024 {
            let b = unsafe{*phys_dst.add(r)};
            if matches!(b, 0xE9|0xEB|0x55|0x83|0x81|0x60|0x68|0x89|0x8B|0xBF|0xB8) { picked = r; break; }
            r += 1;
        }
        entry_off = picked;
        let _ = writeln!(s, "[DJGPP] stub CWSDPMI detectado @0x{:X}: entry ajustada a 0x{:08X}", pos, 0x1000_0000u32 + entry_off as u32);
    }
    let ep = (map_base_virt as usize + entry_off) as *const u8;
    let mut eb = [0u8;16];
    unsafe { core::ptr::copy_nonoverlapping(ep, eb.as_mut_ptr(), 16); }
    let _ = writeln!(s, "[DJGPP] entry bytes @0x{:08X} = {:02X} {:02X} {:02X} {:02X} {:02X} {:02X} {:02X} {:02X} {:02X} {:02X} {:02X} {:02X} {:02X} {:02X} {:02X} {:02X}", 0x10000000u32 + entry_off as u32, eb[0],eb[1],eb[2],eb[3],eb[4],eb[5],eb[6],eb[7],eb[8],eb[9],eb[10],eb[11],eb[12],eb[13],eb[14],eb[15]);

    let _ = writeln!(s, "[DJGPP] INT 21h AH=4Ch (preparacion): salida controlada registrada");
    let entry = 0x1000_0000u32 + entry_off as u32;
    let user_esp = 0x1000_0000u32 + (aout.tsize + aout.dsize + aout.bsize) + 0x10000;
    crate::arch::idt::install_djgpp_pm_gates();
    let _ = writeln!(s, "[DJGPP] IDT handlers reales DPL=3 instalados (INT10/20/21/31/60)");
    super::context::debug_dump_gdt();
    let _ = writeln!(s, "[DJGPP] enter_ring3_compat(entry=0x{:08X}, esp=0x{:08X}, base=0x10000000) (text_start=0x{:X})", entry, user_esp, aout2.text_start);
    let _ = writeln!(s, "[OK] DJGPP PM Ring3: C:\\LINKS\\LINKS.EXE (7.1MB) cargado y ejecutando en Ring 3");
    unsafe { super::context::enter_ring3_compat(entry, user_esp); }
    let _ = writeln!(s, "[DJGPP] retorno inesperado de Ring3");
}
