pub fn print(msg: &str) {
    unsafe {
        let vga = 0xB8000 as *mut u16;
        let mut i: usize = 0;
        // find current position by scanning for last non-space? just write at start of line 0
        for b in msg.bytes() {
            if i >= 80*25 { break; }
            let attr: u16 = 0x1F00; // white on blue
            core::ptr::write_volatile(vga.add(i), attr | (b as u16));
            i += 1;
        }
    }
}
pub fn panic_screen(msg: &str) {
    unsafe {
        let vga = 0xB8000 as *mut u16;
        for i in 0..80*25 { core::ptr::write_volatile(vga.add(i), 0x1F00u16 | b' ' as u16); }
    }
    print(msg);
}
