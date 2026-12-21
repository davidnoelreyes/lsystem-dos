//! Fase 1/2: GDT, TSS, IDT base y paginación 32-bit (estructuras reales).

#[repr(C, packed)]
#[derive(Clone, Copy, Default)]
pub struct GdtEntry { pub limit_lo:u16, pub base_lo:u16, pub base_mid:u8, pub access:u8, pub gran:u8, pub base_hi:u8 }

#[repr(C, packed)]
pub struct GdtPtr { pub limit:u16, pub base:u32 }

#[repr(C, packed)]
#[derive(Clone, Copy, Default)]
pub struct Tss32 {
    pub prev:u32, pub esp0:u32, pub ss0:u32,
    pub esp1:u32, pub ss1:u32, pub esp2:u32, pub ss2:u32,
    pub cr3:u32, pub eip:u32, pub eflags:u32,
    pub eax:u32, pub ecx:u32, pub edx:u32, pub ebx:u32,
    pub esp:u32, pub ebp:u32, pub esi:u32, pub edi:u32,
    pub es:u32, pub cs:u32, pub ss:u32, pub ds:u32, pub fs:u32, pub gs:u32,
    pub ldt:u32, pub trap:u16, pub iomap:u16,
}

pub static mut GDT: [GdtEntry; 8] = [GdtEntry{limit_lo:0,base_lo:0,base_mid:0,access:0,gran:0,base_hi:0};8];
pub static mut TSS: Tss32 = Tss32{prev:0,esp0:0,ss0:0x10,esp1:0,ss1:0,esp2:0,ss2:0,cr3:0,eip:0,eflags:0,eax:0,ecx:0,edx:0,ebx:0,esp:0,ebp:0,esi:0,edi:0,es:0,cs:0,ss:0,ds:0,fs:0,gs:0,ldt:0,trap:0,iomap:104};

fn gdt_entry(base:u32, limit:u32, access:u8, gran:u8) -> GdtEntry {
    GdtEntry { limit_lo:(limit&0xFFFF) as u16, base_lo:(base&0xFFFF) as u16, base_mid:((base>>16)&0xFF) as u8,
        access, gran: (((limit>>16)&0x0F) as u8) | (gran & 0xF0), base_hi:((base>>24)&0xFF) as u8 }
}

pub fn init() {
    unsafe {
        GDT[0] = gdt_entry(0,0,0,0);                 // null
        GDT[1] = gdt_entry(0,0xFFFFF,0x9A,0xCF);    // kernel code 32
        GDT[2] = gdt_entry(0,0xFFFFF,0x92,0xCF);    // kernel data
        GDT[3] = gdt_entry(0,0xFFFFF,0xFA,0xCF);    // user code
        GDT[4] = gdt_entry(0,0xFFFFF,0xF2,0xCF);    // user data
        GDT[5] = gdt_entry(0,0xFFFFF,0x9A,0x0F);    // real-mode compat code 16
        GDT[6] = gdt_entry(0,0xFFFFF,0x92,0x0F);    // real-mode compat data 16
        let tss_base = (&raw const TSS) as u32;
        let tss_limit = core::mem::size_of::<Tss32>() as u32 - 1;
        GDT[7] = gdt_entry(tss_base, tss_limit, 0x89, 0x00); // TSS available
    }
}

// Tablas de paginación identidad (primeros 16MB) - reales.
#[repr(align(4096))]
pub struct PageTable([u32; 1024]);
pub static mut PD: PageTable = PageTable([0;1024]);
pub static mut PT0: PageTable = PageTable([0;1024]);
pub static mut PT1: PageTable = PageTable([0;1024]);
pub static mut PT2: PageTable = PageTable([0;1024]);
pub static mut PT3: PageTable = PageTable([0;1024]);

pub fn init_paging_identity_16mb() {
    unsafe {
        for i in 0..1024usize {
            PT0.0[i] = ((i as u32) * 0x1000) | 3;
            PT1.0[i] = ((i as u32) * 0x1000 + 0x0040_0000) | 3;
            PT2.0[i] = ((i as u32) * 0x1000 + 0x0080_0000) | 3;
            PT3.0[i] = ((i as u32) * 0x1000 + 0x00C0_0000) | 3;
        }
        PD.0[0] = ((&raw const PT0.0 as u32) & 0xFFFF_F000) | 3;
        PD.0[1] = ((&raw const PT1.0 as u32) & 0xFFFF_F000) | 3;
        PD.0[2] = ((&raw const PT2.0 as u32) & 0xFFFF_F000) | 3;
        PD.0[3] = ((&raw const PT3.0 as u32) & 0xFFFF_F000) | 3;
    }
}

pub fn paging_cr3() -> u32 { unsafe { (&raw const PD.0 as u32) & 0xFFFF_F000 } }
