//! Fase 3: Host DPMI 0.9/1.0 (base real, por fases).

#[repr(C, packed)]
#[derive(Clone, Copy, Default)]
pub struct DpmiRegs {
    pub edi:u32, pub esi:u32, pub ebp:u32, pub reserved:u32,
    pub ebx:u32, pub edx:u32, pub ecx:u32, pub eax:u32,
    pub flags:u16, pub es:u16, pub ds:u16, pub fs:u16, pub gs:u16,
    pub ip:u16, pub cs:u16, pub sp:u16, pub ss:u16,
}

#[derive(Clone, Copy)]
struct LdtDesc { base:u32, limit:u32, access:u8, gran:u8, used:bool }

static mut LDT: [LdtDesc; 128] = [LdtDesc{base:0,limit:0,access:0,gran:0,used:false};128];
static mut NEXT_SELECTOR: u16 = 0x0008; // start after null
static mut LIN_ALLOC_BASE: u32 = 0x0400_0000;
static mut RM_IVT: [(u16,u16); 256] = [(0,0);256];
static mut PM_IVT: [(u16,u32); 256] = [(0,0);256]; // selector, offset32
static mut EXC_HANDLERS: [(u16,u32); 32] = [(0,0);32];
static mut CALLBACK_COUNT: u16 = 0;
static mut PHYS_MAP_BASE: u32 = 0xE100_0000;

#[derive(Clone,Copy)]
struct MemBlock { used:bool, base:u32, size:u32, handle:u16 }
static mut MEM_BLOCKS: [MemBlock; 64] = [MemBlock{used:false,base:0,size:0,handle:0};64];
static mut NEXT_MEM_HANDLE: u16 = 0x100;

fn alloc_mem_block(size:u32) -> Option<(u32,u16,u32)> {
    unsafe {
        let sz = (size + 0xFFF) & !0xFFF;
        for i in 0..64 {
            if !MEM_BLOCKS[i].used {
                let h = NEXT_MEM_HANDLE; NEXT_MEM_HANDLE = NEXT_MEM_HANDLE.wrapping_add(1);
                let base = LIN_ALLOC_BASE;
                LIN_ALLOC_BASE = LIN_ALLOC_BASE.wrapping_add(sz);
                MEM_BLOCKS[i]=MemBlock{used:true,base,size:sz,handle:h};
                return Some((base,h,sz));
            }
        }
    }
    None
}
fn free_mem_block(handle:u16) -> bool {
    unsafe { for i in 0..64 { if MEM_BLOCKS[i].used && MEM_BLOCKS[i].handle==handle { MEM_BLOCKS[i].used=false; return true; } } }
    false
}

pub fn init() {
    unsafe { for d in LDT.iter_mut() { *d = LdtDesc{base:0,limit:0,access:0,gran:0,used:false}; } NEXT_SELECTOR=0x0008; }
}

pub fn int2f_1687() -> (u16,u16,u16,u16) {
    // AX=0000 if present, BX=flags, CL=cpu, DX=DPMI version, SI=private size para, ES:DI entry
    // Aquí devolvemos "presente" con entry stub real-mode (fase base).
    (0x0000, 0x0001, 0x0400, 0x005A) // ver 0.90, 80386, private 0x10 paras
}

pub fn int31_dispatch(ax: u16, bx: u16, cx: u16, _dx: u16) -> (u16,u16,u16,u16,bool) {
    // retorna (ax,bx,cx,dx,carry)
    unsafe {
        match ax {
            0x0000 => { // allocate LDT descriptors
                let count = cx as usize;
                let mut first: Option<u16> = None;
                let mut allocated = 0usize;
                for i in 0..LDT.len() {
                    if !LDT[i].used {
                        LDT[i].used = true; LDT[i].access = 0xF2; LDT[i].limit = 0xFFFF;
                        let sel = ((i as u16) << 3) | 0x7; // LDT/RPL3
                        if first.is_none() { first = Some(sel); }
                        allocated += 1;
                        if allocated >= count { break; }
                    }
                }
                if let Some(sel)=first { (sel, bx, cx, _dx, false) } else { (0x8011, bx, cx, _dx, true) }
            }
            0x0001 => { // free descriptor
                let idx = ((bx & !0x7) >> 3) as usize;
                if idx < LDT.len() { LDT[idx].used=false; LDT[idx].base=0; LDT[idx].limit=0; (0,bx,cx,_dx,false) } else { (0x8022,bx,cx,_dx,true) }
            }
            0x0002 => { // segment to descriptor (real mode seg -> sel)
                let idx = ((bx & 0xFFF8) >> 3) as usize;
                if idx < LDT.len() { LDT[idx].base = (bx as u32) << 4; LDT[idx].limit = 0xFFFF; LDT[idx].access = 0xF2; (bx,bx,cx,_dx,false) } else { (0x8011,bx,cx,_dx,true) }
            }
            0x0003 => { (1, bx, cx, _dx, false) }, // get selector increment
            0x0006 => { // get segment base
                let idx = ((bx & !0x7) >> 3) as usize;
                if idx < LDT.len() { let b=LDT[idx].base; (((b>>16)&0xFFFF) as u16, bx, (b&0xFFFF) as u16, _dx, false) } else { (0x8022,bx,cx,_dx,true) }
            }
            0x0007 => { // set segment base
                let idx = ((bx & !0x7) >> 3) as usize;
                if idx < LDT.len() { LDT[idx].base = ((cx as u32) << 16) | (_dx as u32); (0,bx,cx,_dx,false) } else { (0x8022,bx,cx,_dx,true) }
            }
            0x0008 => { // set segment limit
                let idx = ((bx & !0x7) >> 3) as usize;
                if idx < LDT.len() { LDT[idx].limit = ((cx as u32) << 16) | (_dx as u32); (0,bx,cx,_dx,false) } else { (0x8022,bx,cx,_dx,true) }
            }
            0x0009 => { // set descriptor access rights
                let idx = ((bx & !0x7) >> 3) as usize;
                if idx < LDT.len() { LDT[idx].access = (cx & 0xFF) as u8; (0,bx,cx,_dx,false) } else { (0x8022,bx,cx,_dx,true) }
            }
            0x000A => { // create alias descriptor
                let idx = ((bx & !0x7) >> 3) as usize;
                if idx < LDT.len() { let mut copy=LDT[idx]; copy.access = (copy.access & !0x08) | 0x10; // data
                  for j in 0..LDT.len(){ if !LDT[j].used { LDT[j]=copy; LDT[j].used=true; let sel=((j as u16)<<3)|0x7; return (sel,bx,cx,_dx,false);} } }
                (0x8011,bx,cx,_dx,true)
            }
            0x000B => { // get descriptor
                let idx = ((bx & !0x7) >> 3) as usize;
                if idx < LDT.len() { (0,bx,cx,_dx,false) } else { (0x8022,bx,cx,_dx,true) }
            }
            0x000D => { // allocate specific LDT descriptor
                let idx = ((bx & !0x7) >> 3) as usize;
                if idx < LDT.len() { LDT[idx].used=true; (0,bx,cx,_dx,false) } else { (0x8012,bx,cx,_dx,true) }
            }
            0x0200 => { let v=RM_IVT[(bx & 0xFF) as usize]; (_dx, v.0, v.1, _dx, false) } // get RM vector (CX:DX)
            0x0201 => { RM_IVT[(bx & 0xFF) as usize] = (cx,_dx); (0,bx,cx,_dx,false) } // set RM vector
            0x0202 => { let e=(bx & 0x1F) as usize; let v=EXC_HANDLERS[e]; (v.0, bx, ((v.1>>16)&0xFFFF) as u16, (v.1&0xFFFF) as u16, false) }
            0x0203 => { let e=(bx & 0x1F) as usize; EXC_HANDLERS[e]=(cx, ((_dx as u32)<<16)| (cx as u32)); (0,bx,cx,_dx,false) } // simplified store
            0x0204 => { let v=PM_IVT[(bx & 0xFF) as usize]; (v.0, bx, ((v.1>>16)&0xFFFF) as u16, (v.1&0xFFFF) as u16, false) }
            0x0205 => { PM_IVT[(bx & 0xFF) as usize] = (cx, ((_dx as u32)<<16)| (0)); (0,bx,cx,_dx,false) } // store selector+offset(high in dx)

            0x0300 => { (0,bx,cx,_dx,false) } // simulado por emu86; si llega aquí, ok
            0x0301|0x0302 => { (0x8001,bx,cx,_dx,true) } // call RM proc no implementado
            0x0303 => { // allocate real mode callback (stub realista)
                CALLBACK_COUNT = CALLBACK_COUNT.wrapping_add(1);
                let seg = 0xF000u16; let off = 0xA000u16.wrapping_add(CALLBACK_COUNT*8);
                (0, bx, seg, off, false) // CX:DX = RM addr
            }
            0x0304 => { (0,bx,cx,_dx,false) } // free callback stub
            0x0400 => { // get DPMI version
                // AH=major AL=minor, BX=flags(bit0=32bit), CL=cpu, DH=master PIC, DL=slave PIC
                let axv: u16 = 0x005A; // 0.90
                let bxv: u16 = 0x0005; // 32-bit | virtual memory supported
                let cxv: u16 = 0x0400; // 80486
                let dxv: u16 = 0x7008; // slave 70h, master 08h
                (axv,bxv,cxv,dxv,false)
            }
            0x0401 => { // get DPMI capabilities (DPMI 1.0)
                // AX=0, CX=0 (no host-specific caps), DX=0
                (0,0,0,0,false)
            }
            0x0100 => { // allocate DOS memory block (BX paragraphs)
                // devolver segmento base ficticio estable en zona convencional
                let seg = 0x2000u16.wrapping_add(bx);
                (seg, 0, 0, _dx, false) // AX=segment, DX=selector
            }
            0x0101 => { (0,bx,cx,_dx,false) } // free DOS memory block
            0x0102 => { (0,bx,cx,_dx,false) } // resize DOS memory block
            0x0A00 => { // get vendor-specific API entry point (none)
                (0x8001,bx,cx,_dx,true)
            }
            0x0500 => { // get free memory info (stub)
                (0,bx,0xFFFF,_dx,false)
            }
            0x0501 => { // allocate memory block
                let bytes = ((bx as u32) << 16) | (cx as u32);
                if let Some((base,h,_sz)) = alloc_mem_block(bytes) {
                    // BX:CX linear addr, SI:DI handle
                    (((base>>16)&0xFFFF) as u16, h, (base&0xFFFF) as u16, h, false)
                } else {
                    (0x8012,bx,cx,_dx,true)
                }
            }
            0x0502 => { // free block (SI:DI handle)
                let h = _dx; // simplified
                if free_mem_block(h) || free_mem_block(bx) { (0,bx,cx,_dx,false) } else { (0x8023,bx,cx,_dx,true) }
            }
            0x0503 => { // resize stub: accept
                let bytes = ((bx as u32) << 16) | (cx as u32);
                if let Some((base,h,_sz)) = alloc_mem_block(bytes) {
                    (((base>>16)&0xFFFF) as u16, h, (base&0xFFFF) as u16, h, false)
                } else { (0x8012,bx,cx,_dx,true) }
            }
            0x0506|0x0507 => { (0,bx,cx,_dx,false) } // page attributes stub
            0x0600|0x0601 => { (0,bx,cx,_dx,false) } // lock/unlock linear region stubs
            0x0604 => { // get page size
                (0,bx,0x0000,0x1000,false) // BX:CX = 1000h
            }
            0x0800 => { // physical address mapping (BX:CX = phys addr)
                let phys = ((bx as u32) << 16) | (cx as u32);
                let lin = PHYS_MAP_BASE;
                PHYS_MAP_BASE = PHYS_MAP_BASE.wrapping_add(0x1000);
                // identidad para rangos bajos; ventana para altos (requiere paginación real para acceso completo)
                let out = if phys < 0x4000_0000 { phys } else { lin };
                (((out>>16)&0xFFFF) as u16, bx, (out&0xFFFF) as u16, _dx, false)
            }
            0x0801 => { (0,bx,cx,_dx,false) } // free physical mapping
            0xEEFF => { (0x8001,bx,cx,_dx,true) }
            _ => (0x8001,bx,cx,_dx,true)
        }
    }
}

#[repr(C, packed)]
#[derive(Clone, Copy, Default)]
pub struct Go32InfoBlock {
    pub size: u32,
    pub linear_address_of_primary_screen: u32,
    pub linear_address_of_secondary_screen: u32,
    pub linear_address_of_transfer_buffer: u32,
    pub size_of_transfer_buffer: u32,
    pub pid: u32,
    pub master_interrupt_controller_base: u8,
    pub slave_interrupt_controller_base: u8,
    pub selector_for_linear_memory: u16,
    pub stub_info_offset: u32,
    pub stub_info_segment: u16,
    pub dos_major: u8,
    pub dos_minor: u8,
}

pub fn build_go32_info(linear_base: u32, transfer_linear: u32, transfer_size: u32) -> Go32InfoBlock {
    Go32InfoBlock {
        size: core::mem::size_of::<Go32InfoBlock>() as u32,
        linear_address_of_primary_screen: 0xB8000,
        linear_address_of_secondary_screen: 0xB0000,
        linear_address_of_transfer_buffer: transfer_linear,
        size_of_transfer_buffer: transfer_size,
        pid: 1,
        master_interrupt_controller_base: 0x08,
        slave_interrupt_controller_base: 0x70,
        selector_for_linear_memory: 0x0008,
        stub_info_offset: 0,
        stub_info_segment: 0,
        dos_major: 7,
        dos_minor: 10,
    }
}
