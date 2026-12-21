//! Soporte base real (fase 1): XMS stub + DPMI stub + detección DJGPP/COFF.
//! No ejecuta aún binarios DPMI complejos, pero provee interfaces reales.

pub struct XmsStub {
    pub installed: bool,
    pub total_kb: u16,
    pub free_kb: u16,
}

impl XmsStub {
    pub const fn new() -> Self { Self { installed: true, total_kb: 15*1024, free_kb: 14*1024 } }
}

pub static mut XMS: XmsStub = XmsStub::new();

pub struct DpmiStub {
    pub present: bool,
    pub version_major: u8,
    pub version_minor: u8,
}

pub static mut DPMI: DpmiStub = DpmiStub { present: false, version_major: 0, version_minor: 90 };

pub fn dpmi_detect() -> (bool, u8, u8) {
    unsafe { (DPMI.present, DPMI.version_major, DPMI.version_minor) }
}

#[derive(Clone, Copy, Debug)]
pub struct CoffInfo {
    pub is_coff: bool,
    pub machine: u16,
    pub sections: u16,
    pub entry: u32,
}

pub fn parse_coff_go32(image: &[u8]) -> CoffInfo {
    // DJGPP go32 stub es MZ; el payload COFF suele estar embebido.
    // Búsqueda simple de firma COFF (machine 0x014C i386) o string "go32stub".
    let mut info = CoffInfo { is_coff:false, machine:0, sections:0, entry:0 };
    if image.len() < 0x40 { return info; }
    // Buscar cabecera COFF i386
    let mut i = 0usize;
    while i + 20 < image.len() {
        let mach = u16::from_le_bytes([image[i], image[i+1]]);
        let nsec = u16::from_le_bytes([image[i+2], image[i+3]]);
        let optsz = u16::from_le_bytes([image[i+16], image[i+17]]);
        if mach == 0x014C && nsec > 0 && nsec < 40 && optsz < 512 {
            // probable COFF
            info.is_coff = true; info.machine = mach; info.sections = nsec;
            // optional header entry if present
            let opt = i + 20;
            if opt + 16 <= image.len() && optsz >= 16 {
                info.entry = u32::from_le_bytes([image[opt+12],image[opt+13],image[opt+14],image[opt+15]]);
            }
            return info;
        }
        i += 4;
    }
    info
}

pub fn is_djgpp_image(img: &[u8]) -> bool {
    let needles: &[&[u8]] = &[b"CWSDPMI", b"go32stub", b"go32", b"DJGPP"];
    for n in needles { if contains(img, n) { return true; } }
    false
}

fn contains(hay: &[u8], needle: &[u8]) -> bool {
    if needle.is_empty() || needle.len()>hay.len() { return false; }
    for i in 0..=hay.len()-needle.len() { if &hay[i..i+needle.len()]==needle { return true; } }
    false
}
