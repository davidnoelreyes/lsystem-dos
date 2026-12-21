// Rust translation of include/internal.h (oZone GUI, trunk r248)
pub const COMBUF_TEXT_SIZE: l_ulong = 65536;
pub static mut CommonBufferText: [u8; 65536] = todo!();
pub static mut KernelMode: l_ulong = 0;
pub const KERNEL_NORMAL: l_ulong = 0;
pub const KERNEL_SAFE: l_ulong = 1;
pub const KERNEL_RESETUP: l_ulong = 2;
