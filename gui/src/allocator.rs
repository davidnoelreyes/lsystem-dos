use core::alloc;
use core::alloc::Layout;
use core::ptr;

struct SimpleAlloc;

unsafe impl alloc::GlobalAlloc for SimpleAlloc {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        ptr::null_mut()
    }

    unsafe fn dealloc(&self, _ptr: *mut u8, _layout: Layout) {
        // No-op
    }
}

#[global_allocator]
static SIMPLE: SimpleAlloc = SimpleAlloc;
