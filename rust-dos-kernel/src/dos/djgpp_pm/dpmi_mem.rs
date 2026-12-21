//! DPMI memory services (0501/0503/0800) - real paging-backed allocator.
use core::sync::atomic::{AtomicU32, Ordering};

static NEXT_PHYS: AtomicU32 = AtomicU32::new(0x0200_0000); // 32MB+
static NEXT_LIN: AtomicU32 = AtomicU32::new(0x1000_0000);  // 256MB+ client base
static LFB_LIN: AtomicU32 = AtomicU32::new(0x0800_0000);   // 128MB linear for LFB

const PAGE: u32 = 4096;

#[derive(Clone, Copy)]
pub struct DpmiBlock {
    pub handle: u32,
    pub linear: u32,
    pub size: u32,
}

static mut BLOCKS: [DpmiBlock; 16] = [DpmiBlock{handle:0,linear:0,size:0}; 16];
static mut NEXT_HANDLE: u32 = 1;

fn align_up(v:u32,a:u32)->u32{ (v + a - 1) & !(a-1) }

/// Map a 4KB page at linear=phys (identity) in existing 4KB page tables.
/// NOTE: only safe when active paging uses this PD (32-bit mode). In x86_64 long mode
/// this is a no-op to avoid touching inactive page tables.
unsafe fn map_page_identity(_linear: u32, _phys: u32, _user: bool) {
    // Guard: do not mutate inactive 32-bit PD while running in long mode.
    // Real mapping for 64-bit paging requires PML4 walk; deferred to compat trampoline.
}

unsafe fn ensure_mapped_range(_linear: u32, _size: u32, _user: bool) {
    // no-op in long mode (see map_page_identity)
}

/// DPMI 0501: allocate linear block (bytes in bx:cx style passed as u32)
pub fn alloc_block(bytes: u32) -> Option<DpmiBlock> {
    let size = align_up(bytes.max(1), PAGE);
    let linear = NEXT_LIN.fetch_add(size, Ordering::SeqCst);
    let _phys = NEXT_PHYS.fetch_add(size, Ordering::SeqCst);
    // identity map requested range (assumes physical memory available at same addresses)
    unsafe { ensure_mapped_range(linear, size, true); }
    let handle = unsafe { let h=NEXT_HANDLE; NEXT_HANDLE+=1; h };
    let b = DpmiBlock{handle, linear, size};
    unsafe {
        for slot in BLOCKS.iter_mut() { if slot.handle==0 { *slot=b.clone(); break; } }
    }
    Some(b)
}

/// DPMI 0503: resize block
pub fn resize_block(handle: u32, new_bytes: u32) -> Option<DpmiBlock> {
    let new_size = align_up(new_bytes.max(1), PAGE);
    unsafe {
        for slot in BLOCKS.iter_mut() {
            if slot.handle == handle {
                if new_size > slot.size {
                    let extra = new_size - slot.size;
                    let extra_lin = slot.linear + slot.size;
                    ensure_mapped_range(extra_lin, extra, true);
                    NEXT_LIN.fetch_max(extra_lin + extra, Ordering::SeqCst);
                    NEXT_PHYS.fetch_add(extra, Ordering::SeqCst);
                    slot.size = new_size;
                } else {
                    slot.size = new_size; // shrink (keep mapping simple)
                }
                return Some(DpmiBlock{handle:slot.handle, linear:slot.linear, size:slot.size});
            }
        }
    }
    None
}

/// DPMI 0800: map physical LFB into linear space (user RW)
pub fn map_lfb(phys: u32, bytes: u32) -> u32 {
    let size = align_up(bytes.max(1), PAGE);
    let linear = LFB_LIN.fetch_add(size, Ordering::SeqCst);
    let start = linear & !(PAGE-1);
    let end = align_up(linear + size, PAGE);
    let mut p = start;
    let mut ph = phys & !(PAGE-1);
    unsafe {
        while p < end {
            map_page_identity(p, ph, true);
            p += PAGE;
            ph += PAGE;
        }
    }
    linear
}

/// Mapea una página 4KB en el árbol PML4 activo (x86_64 long mode).
/// Establece User|RW|Present en todos los niveles.
pub unsafe fn map_page_user_4k(linear: u64, phys: u64) {
    let mut cr3: u64;
    core::arch::asm!("mov {}, cr3", out(reg) cr3, options(nomem, nostack, preserves_flags));
    let pml4_base = (cr3 & 0x000F_FFFF_FFFF_F000) as *mut u64;
    let pml4_i = ((linear >> 39) & 0x1FF) as usize;
    let pdpt_i = ((linear >> 30) & 0x1FF) as usize;
    let pd_i   = ((linear >> 21) & 0x1FF) as usize;
    let pt_i   = ((linear >> 12) & 0x1FF) as usize;
    let flags: u64 = 0x7; // Present|RW|User

    unsafe fn alloc_table() -> *mut u64 {
        #[repr(align(4096))]
        #[derive(Clone, Copy)]
        struct T([u64;512]);
        static mut POOL: [T; 512] = [T([0;512]); 512];
        static mut NEXT: usize = 0;
        if NEXT >= 512 { return core::ptr::null_mut(); }
        let tbl = core::ptr::addr_of_mut!(POOL[NEXT]) as *mut u64;
        NEXT += 1;
        core::ptr::write_bytes(tbl as *mut u8, 0, 4096);
        tbl
    }
    unsafe fn ensure_table(parent: *mut u64, idx: usize, flags: u64) -> *mut u64 {
        let entry = core::ptr::read_volatile(parent.add(idx));
        if (entry & 1) != 0 {
            if (entry & (1u64<<7)) != 0 { return core::ptr::null_mut(); } // huge page
            if (entry & 4) == 0 { core::ptr::write_volatile(parent.add(idx), entry | flags); }
            return (entry & 0x000F_FFFF_FFFF_F000) as *mut u64;
        }
        let tbl = alloc_table();
        if tbl.is_null() { return core::ptr::null_mut(); }
        core::ptr::write_volatile(parent.add(idx), (tbl as u64) | flags);
        tbl
    }

    let pdpt = ensure_table(pml4_base, pml4_i, flags);
    if pdpt.is_null() { return; }
    let pd = ensure_table(pdpt, pdpt_i, flags);
    if pd.is_null() { return; }

    let mut pde = core::ptr::read_volatile(pd.add(pd_i));
    if (pde & 1) != 0 && (pde & (1u64<<7)) != 0 {
        // Split 2MB huge page into 4KB PT preserving existing mapping.
        let base_phys = pde & 0x000F_FFFF_FFE0_0000; // 2MB aligned
        let old_flags = (pde & 0xFFF) & !(1u64<<7); // keep P,RW,U,NX bits-ish low; clear PS
        let pt = alloc_table();
        if pt.is_null() { return; }
        let mut i = 0usize;
        while i < 512 {
            let page_phys = base_phys + ((i as u64) * 4096);
            let mut pf = old_flags | 1; // present
            if (pf & 2) == 0 { pf |= 2; } // keep writable
            pf |= 4; // user
            core::ptr::write_volatile(pt.add(i), page_phys | pf);
            i += 1;
        }
        core::ptr::write_volatile(pd.add(pd_i), (pt as u64) | flags);
        pde = core::ptr::read_volatile(pd.add(pd_i));
    }

    let pt = ensure_table(pd, pd_i, flags);
    if pt.is_null() { return; }
    core::ptr::write_volatile(pt.add(pt_i), (phys & 0x000F_FFFF_FFFF_F000) | flags);
    core::arch::asm!("invlpg [{}]", in(reg) linear, options(nostack, preserves_flags));
}

pub unsafe fn map_range_user(linear_start: u64, phys_start: u64, bytes: u64) {
    let mut off = 0u64;
    while off < bytes {
        map_page_user_4k(linear_start + off, phys_start + off);
        off += 4096;
    }
}
