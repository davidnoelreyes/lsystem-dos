use core::alloc::{GlobalAlloc, Layout};
use core::mem::{align_of, size_of};
use core::ptr::null_mut;
use core::sync::atomic::{AtomicBool, Ordering};

const HEAP_SIZE: usize = 8 * 1024 * 1024;

#[repr(align(16))]
struct HeapMem([u8; HEAP_SIZE]);
static mut HEAP: HeapMem = HeapMem([0; HEAP_SIZE]);

#[derive(Clone, Copy)]
struct Block {
    size: usize,      // payload size
    free: bool,
    next: *mut Block,
}
const MIN_BLOCK: usize = 32;

static mut HEAD: *mut Block = null_mut();
static mut HEAP_INIT: bool = false;
static LOCK: AtomicBool = AtomicBool::new(false);
static mut SAVED_IF: bool = false;

struct SpinLock;
impl SpinLock {
    fn lock() {
        let flags: u64;
        unsafe { core::arch::asm!("pushfq; pop {}", out(reg) flags, options(nomem, preserves_flags)); }
        let if_enabled = (flags & (1 << 9)) != 0;
        unsafe { core::arch::asm!("cli", options(nomem, nostack)); }
        while LOCK.compare_exchange(false, true, Ordering::Acquire, Ordering::Relaxed).is_err() {
            core::hint::spin_loop();
        }
        unsafe { SAVED_IF = if_enabled; }
    }
    fn unlock() {
        let restore = unsafe { SAVED_IF };
        LOCK.store(false, Ordering::Release);
        if restore { unsafe { core::arch::asm!("sti", options(nomem, nostack)); } }
    }
}

pub struct FreeListAlloc;

unsafe fn init_heap() {
    if HEAP_INIT { return; }
    let base = core::ptr::addr_of_mut!(HEAP.0) as *mut u8;
    let b = base as *mut Block;
    (*b).size = HEAP_SIZE - size_of::<Block>();
    (*b).free = true;
    (*b).next = null_mut();
    HEAD = b;
    HEAP_INIT = true;
}

unsafe fn align_up(v: usize, a: usize) -> usize { (v + a - 1) & !(a - 1) }

unsafe fn split(block: *mut Block, need: usize) {
    let total = (*block).size;
    if total >= need + size_of::<Block>() + MIN_BLOCK {
        let new_addr = (block as usize) + size_of::<Block>() + need;
        let new_block = new_addr as *mut Block;
        (*new_block).size = total - need - size_of::<Block>();
        (*new_block).free = true;
        (*new_block).next = (*block).next;
        (*block).size = need;
        (*block).next = new_block;
    }
}

unsafe fn coalesce() {
    let mut cur = HEAD;
    while !cur.is_null() && !(*cur).next.is_null() {
        let next = (*cur).next;
        if (*cur).free && (*next).free {
            let end = (cur as usize) + size_of::<Block>() + (*cur).size;
            if end == next as usize {
                (*cur).size += size_of::<Block>() + (*next).size;
                (*cur).next = (*next).next;
                continue;
            }
        }
        cur = next;
    }
}

unsafe impl GlobalAlloc for FreeListAlloc {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        SpinLock::lock();
        init_heap();
        let align = layout.align().max(align_of::<Block>());
        let size = layout.size().max(1);
        let mut cur = HEAD;
        while !cur.is_null() {
            if (*cur).free {
                let payload = (cur as usize) + size_of::<Block>();
                let aligned = align_up(payload, align);
                let pad = aligned - payload;
                let need = pad + size;
                if (*cur).size >= need {
                    // if padding is large, we could split front; simple approach: split tail only
                    if pad >= size_of::<Block>() + MIN_BLOCK {
                        // split front padding into a free block
                        let new_addr = aligned - size_of::<Block>();
                        let new_block = new_addr as *mut Block;
                        (*new_block).size = (*cur).size - pad;
                        (*new_block).free = true;
                        (*new_block).next = (*cur).next;
                        (*cur).size = pad - size_of::<Block>();
                        (*cur).free = true;
                        (*cur).next = new_block;
                        cur = new_block;
                        // fallthrough to allocate cur
                        // but ensure aligned
                    }
                    let payload2 = (cur as usize) + size_of::<Block>();
                    let aligned2 = align_up(payload2, align);
                    let pad2 = aligned2 - payload2;
                    let need2 = pad2 + size;
                    if (*cur).size >= need2 && pad2 == 0 {
                        split(cur, need2);
                        (*cur).free = false;
                        SpinLock::unlock();
                        return payload2 as *mut u8;
                    } else if (*cur).size >= need2 {
                        // consume with pad (waste small pad)
                        split(cur, need2);
                        (*cur).free = false;
                        SpinLock::unlock();
                        return aligned2 as *mut u8;
                    }
                }
            }
            cur = (*cur).next;
        }
        SpinLock::unlock();
        null_mut()
    }

    unsafe fn dealloc(&self, ptr: *mut u8, _layout: Layout) {
        if ptr.is_null() { return; }
        SpinLock::lock();
        init_heap();
        let block = (ptr as usize - size_of::<Block>()) as *mut Block;
        // basic sanity: block must be inside heap
        let base = core::ptr::addr_of!(HEAP.0) as usize;
        let end = base + HEAP_SIZE;
        if (block as usize) >= base && (block as usize) < end {
            (*block).free = true;
            coalesce();
        }
        SpinLock::unlock();
    }
}

#[global_allocator]
static ALLOC: FreeListAlloc = FreeListAlloc;

pub fn heap_stats() -> (usize, usize) {
    SpinLock::lock();
    unsafe {
        init_heap();
        let mut used = 0usize;
        let mut free = 0usize;
        let mut cur = HEAD;
        while !cur.is_null() {
            if (*cur).free { free += (*cur).size; } else { used += (*cur).size; }
            cur = (*cur).next;
        }
        SpinLock::unlock();
        (used, free)
    }
}
