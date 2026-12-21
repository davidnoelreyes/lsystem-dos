//! Fase 4: cargador DJGPP go32/COFF (parser y carga base real).

#[derive(Clone, Copy, Debug, Default)]
pub struct MzHeader {
    pub e_magic: u16,
    pub e_cblp: u16,
    pub e_cp: u16,
    pub e_cparhdr: u16,
    pub e_minalloc: u16,
    pub e_maxalloc: u16,
    pub e_ss: u16,
    pub e_sp: u16,
    pub e_ip: u16,
    pub e_cs: u16,
}

#[derive(Clone, Copy, Debug, Default)]
pub struct CoffHeader {
    pub machine: u16,
    pub n_sections: u16,
    pub time: u32,
    pub symptr: u32,
    pub nsyms: u32,
    pub opt_size: u16,
    pub flags: u16,
}

#[derive(Clone, Copy, Debug, Default)]
pub struct AoutHeader {
    pub magic: u16,
    pub vstamp: u16,
    pub tsize: u32,
    pub dsize: u32,
    pub bsize: u32,
    pub entry: u32,
    pub text_start: u32,
    pub data_start: u32,
}

#[derive(Clone, Copy, Debug, Default)]
pub struct SectionHeader {
    pub name: [u8;8],
    pub paddr: u32,
    pub vaddr: u32,
    pub size: u32,
    pub scnptr: u32,
    pub relptr: u32,
    pub lnnoptr: u32,
    pub nreloc: u16,
    pub nlnno: u16,
    pub flags: u32,
}

pub fn parse_mz(image: &[u8]) -> Option<MzHeader> {
    if image.len() < 0x1C { return None; }
    let magic = u16::from_le_bytes([image[0], image[1]]);
    if magic != 0x5A4D { return None; }
    Some(MzHeader {
        e_magic: magic,
        e_cblp: u16::from_le_bytes([image[2],image[3]]),
        e_cp: u16::from_le_bytes([image[4],image[5]]),
        e_cparhdr: u16::from_le_bytes([image[8],image[9]]),
        e_minalloc: u16::from_le_bytes([image[10],image[11]]),
        e_maxalloc: u16::from_le_bytes([image[12],image[13]]),
        e_ss: u16::from_le_bytes([image[14],image[15]]),
        e_sp: u16::from_le_bytes([image[16],image[17]]),
        e_ip: u16::from_le_bytes([image[20],image[21]]),
        e_cs: u16::from_le_bytes([image[22],image[23]]),
    })
}

pub fn mz_payload_offset(mz: &MzHeader) -> usize {
    let mut off = (mz.e_cp as usize) * 512;
    let rem = mz.e_cblp as usize;
    if rem != 0 { off = off.saturating_sub(512 - rem); }
    let hdr = (mz.e_cparhdr as usize) * 16;
    if off < hdr { hdr } else { off }
}

pub fn parse_coff_at(image: &[u8], off: usize) -> Option<(CoffHeader, AoutHeader)> {
    if off + 20 > image.len() { return None; }
    let h = CoffHeader {
        machine: u16::from_le_bytes([image[off],image[off+1]]),
        n_sections: u16::from_le_bytes([image[off+2],image[off+3]]),
        time: u32::from_le_bytes([image[off+4],image[off+5],image[off+6],image[off+7]]),
        symptr: u32::from_le_bytes([image[off+8],image[off+9],image[off+10],image[off+11]]),
        nsyms: u32::from_le_bytes([image[off+12],image[off+13],image[off+14],image[off+15]]),
        opt_size: u16::from_le_bytes([image[off+16],image[off+17]]),
        flags: u16::from_le_bytes([image[off+18],image[off+19]]),
    };
    if h.machine != 0x014C { return None; }
    let mut a = AoutHeader::default();
    let aoff = off + 20;
    if h.opt_size >= 28 && aoff + 28 <= image.len() {
        a.magic = u16::from_le_bytes([image[aoff],image[aoff+1]]);
        a.vstamp = u16::from_le_bytes([image[aoff+2],image[aoff+3]]);
        a.tsize = u32::from_le_bytes([image[aoff+4],image[aoff+5],image[aoff+6],image[aoff+7]]);
        a.dsize = u32::from_le_bytes([image[aoff+8],image[aoff+9],image[aoff+10],image[aoff+11]]);
        a.bsize = u32::from_le_bytes([image[aoff+12],image[aoff+13],image[aoff+14],image[aoff+15]]);
        a.entry = u32::from_le_bytes([image[aoff+16],image[aoff+17],image[aoff+18],image[aoff+19]]);
        a.text_start = u32::from_le_bytes([image[aoff+20],image[aoff+21],image[aoff+22],image[aoff+23]]);
        a.data_start = u32::from_le_bytes([image[aoff+24],image[aoff+25],image[aoff+26],image[aoff+27]]);
    }
    Some((h,a))
}

pub fn find_coff(image: &[u8]) -> Option<usize> {
    if let Some(mz) = parse_mz(image) {
        let off = mz_payload_offset(&mz);
        if parse_coff_at(image, off).is_some() { return Some(off); }
    }
    let mut i=0usize;
    while i+20 < image.len() { if parse_coff_at(image,i).is_some() { return Some(i); } i+=4; }
    None
}

pub fn parse_sections(image: &[u8], coff_off: usize, coff: &CoffHeader, out: &mut [SectionHeader; 32]) -> usize {
    let aoff = coff_off + 20 + (coff.opt_size as usize);
    let mut n = 0usize;
    for i in 0..(coff.n_sections as usize) {
        if n >= out.len() { break; }
        let off = aoff + i*40;
        if off + 40 > image.len() { break; }
        let mut name=[0u8;8];
        name.copy_from_slice(&image[off..off+8]);
        out[n] = SectionHeader {
            name,
            paddr: u32::from_le_bytes([image[off+8],image[off+9],image[off+10],image[off+11]]),
            vaddr: u32::from_le_bytes([image[off+12],image[off+13],image[off+14],image[off+15]]),
            size: u32::from_le_bytes([image[off+16],image[off+17],image[off+18],image[off+19]]),
            scnptr: u32::from_le_bytes([image[off+20],image[off+21],image[off+22],image[off+23]]),
            relptr: u32::from_le_bytes([image[off+24],image[off+25],image[off+26],image[off+27]]),
            lnnoptr: u32::from_le_bytes([image[off+28],image[off+29],image[off+30],image[off+31]]),
            nreloc: u16::from_le_bytes([image[off+32],image[off+33]]),
            nlnno: u16::from_le_bytes([image[off+34],image[off+35]]),
            flags: u32::from_le_bytes([image[off+36],image[off+37],image[off+38],image[off+39]]),
        };
        n+=1;
    }
    n
}

#[derive(Clone,Copy,Debug,Default)]
pub struct LoadInfo { pub entry:u32, pub relocs:usize, pub text_size:u32, pub data_size:u32, pub bss_size:u32, pub image_base:usize }

pub fn load_image(image: &[u8], mem: &mut [u8], base: usize) -> Option<LoadInfo> {
    let coff_off = find_coff(image)?;
    let (coff, aout) = parse_coff_at(image, coff_off)?;
    let mut secs=[SectionHeader::default();32];
    let n = parse_sections(image, coff_off, &coff, &mut secs);
    for i in 0..n {
        let s = secs[i];
        let dst = base + (s.vaddr as usize);
        let sz = s.size as usize;
        let src = s.scnptr as usize;
        if sz == 0 { continue; }
        if dst+sz > mem.len() { return None; }
        if src>0 && src+sz <= image.len() {
            mem[dst..dst+sz].copy_from_slice(&image[src..src+sz]);
        } else {
            // BSS/zero fill
            for b in &mut mem[dst..dst+sz] { *b = 0; }
        }
    }
    // zero bss (after data)
    let bss_start = base + (aout.data_start as usize) + (aout.dsize as usize);
    let bss_size = aout.bsize as usize;
    if bss_size>0 && bss_start+bss_size <= mem.len() {
        for b in &mut mem[bss_start..bss_start+bss_size] { *b=0; }
    }
    let relocs = apply_relocs(image, coff_off, &coff, &secs, n, mem, base);
    Some(LoadInfo{entry:aout.entry, relocs, text_size:aout.tsize, data_size:aout.dsize, bss_size:aout.bsize, image_base:base})
}

#[derive(Clone, Copy, Debug, Default)]
pub struct CoffReloc {
    pub vaddr: u32,
    pub symidx: u32,
    pub rtype: u16,
}

pub fn apply_relocs(image: &[u8], coff_off: usize, coff: &CoffHeader, secs: &[SectionHeader], nsecs: usize, mem: &mut [u8], base: usize) -> usize {
    // Aplica relocaciones COFF i386 básicas. Retorna número aplicado.
    let mut applied = 0usize;
    let symtab = coff_off + (coff.symptr as usize);
    let strtab = symtab + (coff.nsyms as usize) * 18;
    for si in 0..nsecs {
        let s = secs[si];
        let relptr = s.relptr as usize;
        let nrel = s.nreloc as usize;
        for r in 0..nrel {
            let off = relptr + r * 10;
            if off + 10 > image.len() { break; }
            let vaddr = u32::from_le_bytes([image[off],image[off+1],image[off+2],image[off+3]]) as usize;
            let symidx = u32::from_le_bytes([image[off+4],image[off+5],image[off+6],image[off+7]]) as usize;
            let rtype = u16::from_le_bytes([image[off+8],image[off+9]]);
            // obtener valor símbolo
            let mut symval: u32 = 0;
            let symoff = symtab + symidx * 18;
            if symoff + 18 <= image.len() {
                let scnum = i16::from_le_bytes([image[symoff+12], image[symoff+13]]);
                let svalue = u32::from_le_bytes([image[symoff+8],image[symoff+9],image[symoff+10],image[symoff+11]]);
                if scnum > 0 {
                    let secidx = (scnum - 1) as usize;
                    if secidx < nsecs {
                        symval = (base as u32).wrapping_add(secs[secidx].vaddr).wrapping_add(svalue);
                    }
                } else {
                    // externo/undefined: dejar como 0 (no resuelto aquí)
                    symval = svalue;
                }
            }
            let target = base + vaddr;
            if target + 4 > mem.len() { continue; }
            let cur = u32::from_le_bytes([mem[target],mem[target+1],mem[target+2],mem[target+3]]);
            let newv = match rtype {
                0x14 => cur.wrapping_add(symval), // REL32
                0x06 => cur.wrapping_add(symval), // DIR32
                0x07 => cur.wrapping_add(symval), // DIR32NB? treat as add
                _ => cur,
            };
            mem[target..target+4].copy_from_slice(&newv.to_le_bytes());
            applied += 1;
        }
    }
    let _ = strtab;
    applied
}

#[repr(C, packed)]
#[derive(Clone, Copy, Default)]
pub struct Go32InfoBlock {
    pub size_of_this_structure_in_bytes: u32,
    pub linear_address_of_primary_screen: u32,
    pub linear_address_of_secondary_screen: u32,
    pub linear_address_of_transfer_buffer: u32,
    pub size_of_transfer_buffer: u32,
    pub pid: u32,
    pub master_interrupt_controller_base: u8,
    pub slave_interrupt_controller_base: u8,
    pub selector_for_linear_memory: u16,
    pub lpstubinfo: u32,
    pub lpstubinfo_high: u16,
    pub run_mode_info: u16,
    pub run_mode_info_high: u16,
}

pub fn build_go32_info(transfer_linear: u32, transfer_size: u32, lfb_linear: u32) -> Go32InfoBlock {
    Go32InfoBlock {
        size_of_this_structure_in_bytes: core::mem::size_of::<Go32InfoBlock>() as u32,
        linear_address_of_primary_screen: 0x000B_8000,
        linear_address_of_secondary_screen: lfb_linear,
        linear_address_of_transfer_buffer: transfer_linear,
        size_of_transfer_buffer: transfer_size,
        pid: 1,
        master_interrupt_controller_base: 0x08,
        slave_interrupt_controller_base: 0x70,
        selector_for_linear_memory: 0x0008 | 0x7, // LDT selector placeholder
        lpstubinfo: 0,
        lpstubinfo_high: 0,
        run_mode_info: 0,
        run_mode_info_high: 0,
    }
}
