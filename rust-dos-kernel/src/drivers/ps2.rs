//! Controlador PS/2 mínimo: teclado (set 1) y ratón (paquetes de 3 bytes).
//! Polling + IRQ handlers. Init inspirado en redox-os/drivers ps2d (ACK/retry/config).
//! Mantiene scancode set 1 (traducción del 8042 habilitada) para el decoder propio.

use crate::arch::io::{inb, outb};
use core::sync::atomic::{AtomicBool, Ordering};

const DATA: u16 = 0x60;
const STATUS: u16 = 0x64;
const CMD: u16 = 0x64;

#[derive(Clone, Copy, Debug, Default)]
pub struct MouseState {
    pub x: i32,
    pub y: i32,
    pub buttons: u8, // bit0 izq, bit1 der, bit2 medio
}

static mut KEY_QUEUE: [u8; 256] = [0; 256];
static mut KEY_HEAD: usize = 0;
static mut KEY_TAIL: usize = 0;

static mut MOUSE_PACKET: [u8; 3] = [0; 3];
static mut MOUSE_CYCLE: u8 = 0;
static mut MOUSE: MouseState = MouseState { x: 640, y: 360, buttons: 0 };
static MOUSE_CHANGED: AtomicBool = AtomicBool::new(false);

#[inline(always)]
fn without_interrupts<R>(f: impl FnOnce() -> R) -> R {
    let flags: u64;
    unsafe { core::arch::asm!("pushfq; pop {}", out(reg) flags, options(nomem, preserves_flags)); }
    let was_enabled = flags & (1 << 9) != 0;
    if was_enabled { unsafe { core::arch::asm!("cli", options(nomem, nostack)); } }
    let r = f();
    if was_enabled { unsafe { core::arch::asm!("sti", options(nomem, nostack)); } }
    r
}

fn wait_write() -> bool {
    for _ in 0..100_000 {
        if unsafe { inb(STATUS) } & 0x02 == 0 { return true; }
    }
    false
}

fn wait_read() -> bool {
    for _ in 0..100_000 {
        if unsafe { inb(STATUS) } & 0x01 != 0 { return true; }
    }
    false
}

fn flush_output() {
    for _ in 0..64 {
        if unsafe { inb(STATUS) } & 0x01 == 0 { break; }
        let _ = unsafe { inb(DATA) };
    }
}

fn controller_cmd(cmd: u8) {
    let _ = wait_write();
    unsafe { outb(CMD, cmd) };
}

fn write_data(byte: u8) -> bool {
    if !wait_write() { return false; }
    unsafe { outb(DATA, byte) };
    true
}

fn read_data() -> Option<u8> {
    if !wait_read() { return None; }
    Some(unsafe { inb(DATA) })
}

fn push_key(scancode: u8) {
    without_interrupts(|| unsafe {
        let next = (KEY_HEAD + 1) % KEY_QUEUE.len();
        if next != KEY_TAIL {
            KEY_QUEUE[KEY_HEAD] = scancode;
            KEY_HEAD = next;
        }
    });
}

pub fn pop_scancode() -> Option<u8> {
    without_interrupts(|| unsafe {
        if KEY_TAIL == KEY_HEAD {
            return None;
        }
        let v = KEY_QUEUE[KEY_TAIL];
        KEY_TAIL = (KEY_TAIL + 1) % KEY_QUEUE.len();
        Some(v)
    })
}

pub fn inject_scancode(sc: u8) {
    push_key(sc);
}

pub fn mouse_state() -> MouseState { without_interrupts(|| unsafe { MOUSE }) }
static mut BTN_Q: [u8; 16] = [0; 16];
static mut BTN_H: usize = 0;
static mut BTN_T: usize = 0;

fn btn_push(b: u8) { unsafe { let n = (BTN_H + 1) % 16; if n != BTN_T { BTN_Q[BTN_H] = b; BTN_H = n; } } }

/// Consume el siguiente estado de botones pendiente (no se pierden clicks).
pub fn mouse_take_changed() -> bool {
    let had = MOUSE_CHANGED.swap(false, Ordering::Relaxed);
    let ev = without_interrupts(|| unsafe {
        if BTN_T != BTN_H {
            MOUSE.buttons = BTN_Q[BTN_T];
            BTN_T = (BTN_T + 1) % 16;
            true
        } else { false }
    });
    had || ev
}

pub fn inject_mouse(dx: i32, dy: i32, buttons: u8) {
    without_interrupts(|| unsafe {
        MOUSE.x = (MOUSE.x + dx).clamp(0, 1279);
        MOUSE.y = (MOUSE.y + dy).clamp(0, 719);
        MOUSE.buttons = buttons & 0x07;
    });
    MOUSE_CHANGED.store(true, Ordering::Relaxed);
}

fn handle_mouse_byte(byte: u8) {
    unsafe {
        match MOUSE_CYCLE {
            0 => { if byte & 0x08 != 0 { MOUSE_PACKET[0] = byte; MOUSE_CYCLE = 1; } }
            1 => { MOUSE_PACKET[1] = byte; MOUSE_CYCLE = 2; }
            2 => { MOUSE_PACKET[2] = byte; MOUSE_CYCLE = 0; apply_mouse_packet(MOUSE_PACKET); }
            _ => MOUSE_CYCLE = 0,
        }
    }
}

static PS2_SC_LOG_COUNT: core::sync::atomic::AtomicU32 = core::sync::atomic::AtomicU32::new(0);

fn log_sc(sc:u8, src:&str) {
    let n = PS2_SC_LOG_COUNT.fetch_add(1, core::sync::atomic::Ordering::Relaxed);
    if n < 16 {
        use core::fmt::Write;
        let mut sp = crate::arch::serial::SerialPort::com1();
        let _ = write!(sp, "[PS2-SC] {:02X} src={}\n", sc, src);
    }
}

pub fn handle_keyboard_irq() {
    // drenar todos los bytes de teclado pendientes (evita perdidas bajo carga)
    for _ in 0..64 {
        let status = unsafe { inb(STATUS) };
        if status & 0x01 == 0 { break; }
        if status & 0x20 != 0 { break; } // dato de raton: lo maneja IRQ12
        let sc = unsafe { inb(DATA) };
        log_sc(sc, "irq");
        push_key(sc);
    }
}

pub fn handle_mouse_irq() {
    // drenar todos los bytes de raton pendientes
    for _ in 0..64 {
        let status = unsafe { inb(STATUS) };
        if status & 0x01 == 0 { break; }
        if status & 0x20 == 0 { break; } // dato de teclado: lo maneja IRQ1
        let byte = unsafe { inb(DATA) };
        handle_mouse_byte(byte);
    }
}

/// Polling fallback: drena el controlador PS/2 (teclado y ratón).
pub fn poll() {
    for _ in 0..64 {
        let status = unsafe { inb(STATUS) };
        if status & 0x01 == 0 { break; }
        let data = unsafe { inb(DATA) };
        if status & 0x20 != 0 {
            handle_mouse_byte(data);
        } else {
            // filtrar ACK/RESEND/BAT comunes en polling
            if data == 0xFA || data == 0xFE || data == 0xAA || data == 0xEE || data == 0xFC { continue; }
            log_sc(data, "poll");
            push_key(data);
        }
    }
}

/// Fallback solo teclado (no roba bytes de raton).
pub fn poll_keyboard_fallback() {
    for _ in 0..32 {
        let status = unsafe { inb(STATUS) };
        if status & 0x01 == 0 { break; }
        let data = unsafe { inb(DATA) };
        if status & 0x20 != 0 {
            // byte de raton: no consumir aqui, dejar a IRQ12/poll mouse
            // pero si no lo consumimos, nos quedamos atascados; empujarlo al handler de raton
            handle_mouse_byte(data);
            continue;
        }
        if data == 0xFA || data == 0xFE || data == 0xAA || data == 0xEE || data == 0xFC { continue; }
        log_sc(data, "poll");
        push_key(data);
    }
}

unsafe fn apply_mouse_packet(packet: [u8; 3]) {
    let flags = packet[0];
    if flags & 0xC0 != 0 { return; }
    let mut dx = packet[1] as i32;
    let mut dy = packet[2] as i32;
    if flags & 0x10 != 0 { dx -= 256; }
    if flags & 0x20 != 0 { dy -= 256; }
    MOUSE.x = (MOUSE.x + dx).clamp(0, 1279);
    MOUSE.y = (MOUSE.y - dy).clamp(0, 719);
    let newb = flags & 0x07;
    let last = if BTN_T != BTN_H { BTN_Q[(BTN_H + 15) % 16] } else { MOUSE.buttons };
    if newb != last { btn_push(newb); }
    MOUSE_CHANGED.store(true, Ordering::Relaxed);
}

fn mouse_write(byte: u8) -> Option<u8> {
    controller_cmd(0xD4);
    if !write_data(byte) { return None; }
    // leer ACK/RESEND si llega
    for _ in 0..4 {
        if let Some(r) = read_data() {
            if r == 0xFA || r == 0xFE || r == 0xAA { return Some(r); }
            // podría ser dato de teclado; guardarlo
            push_key(r);
        } else { break; }
    }
    None
}

fn keyboard_cmd(byte: u8) -> Option<u8> {
    if !write_data(byte) { return None; }
    for _ in 0..4 {
        if let Some(r) = read_data() {
            if r == 0xFA || r == 0xFE || r == 0xAA { return Some(r); }
            // puede ser scancode suelto
            push_key(r);
        } else { break; }
    }
    None
}

fn keyboard_cmd_data(cmd: u8, data: u8) -> Option<u8> {
    for _ in 0..3 {
        let r = keyboard_cmd(cmd);
        if matches!(r, Some(0xFA)) {
            if !write_data(data) { return None; }
            return read_data();
        }
        if matches!(r, Some(0xFE)) { continue; }
        break;
    }
    None
}

pub fn set_keyboard_leds(scroll: bool, num: bool, caps: bool) {
    let mut mask = 0u8;
    if scroll { mask |= 1; }
    if num { mask |= 2; }
    if caps { mask |= 4; }
    // 0xED = set LEDs
    let _ = write_data(0xED);
    // ack
    let _ = read_data();
    let _ = write_data(mask);
    let _ = read_data();
}

pub fn init() {
    // Deshabilitar puertos mientras configuramos.
    controller_cmd(0xAD);
    controller_cmd(0xA7);
    flush_output();

    // Configuración: IRQ1/IRQ2 habilitadas, traducción set1 habilitada.
    controller_cmd(0x20);
    let mut config = read_data().unwrap_or(0x47);
    config |= 0x01;  // IRQ1 teclado
    config |= 0x02;  // IRQ12 ratón (vía segundo puerto)
    config |= 1 << 6; // traducción a set 1
    config &= !(1 << 4); // habilitar clock teclado
    config &= !(1 << 5); // habilitar clock ratón
    controller_cmd(0x60);
    let _ = write_data(config);

    // Self-test controlador (puede resetear config en algunos 8042)
    controller_cmd(0xAA);
    let _ = read_data();

    // Re-escribir config tras self-test: IRQ1+IRQ12+traduccion set1
    controller_cmd(0x20);
    let mut config2 = read_data().unwrap_or(0x47);
    config2 |= 0x01;  // IRQ1 teclado
    config2 |= 0x02;  // IRQ12 raton
    config2 |= 1 << 6; // traduccion scancode set2->set1
    config2 &= !(1 << 4); // habilitar clock teclado
    config2 &= !(1 << 5); // habilitar clock raton
    controller_cmd(0x60);
    let _ = write_data(config2);

    // Test puertos (best-effort)
    controller_cmd(0xAB);
    let _ = read_data();
    controller_cmd(0xA9);
    let _ = read_data();

    // Habilitar puertos
    controller_cmd(0xAE);
    controller_cmd(0xA8);

    // Reset teclado (best-effort)
    let _ = write_data(0xFF);
    let _ = read_data(); // ACK
    let _ = read_data(); // BAT

    // Defaults + enable scanning (0xF4) + ACK
    let _ = keyboard_cmd(0xF6); // set defaults
    // El 8042 tiene la traduccion set2->set1 activada (bit 6): el teclado debe
    // quedar en set 2 o los makes llegan corruptos (los breaks pasan intactos).
    let _ = keyboard_cmd_data(0xF0, 0x02); // select scancode set 2
    if write_data(0xF4) {
        // esperar ACK 0xFA
        for _ in 0..8 {
            if let Some(r) = read_data() {
                if r == 0xFA { break; }
                push_key(r);
            } else { break; }
        }
    }

    // Ratón: defaults + enable reporting
    let _ = mouse_write(0xF6);
    let _ = mouse_write(0xF4);

    // Drenar bytes pendientes y limpiar cola (incluye bytes atascados que bloquean IRQ1)
    for _ in 0..256 {
        let st = unsafe { inb(STATUS) };
        if st & 0x01 == 0 { break; }
        let _b = unsafe { inb(DATA) };
        // descartar todo: teclado/raton espurio de init
    }
    unsafe { KEY_HEAD = 0; KEY_TAIL = 0; MOUSE_CYCLE = 0; }

    // Desenmascarar IRQ1 (teclado) e IRQ2 (cascada) en PIC maestro
    let mask = unsafe { inb(0x21) } & !0x06;
    unsafe { outb(0x21, mask); }
    // IRQ12 (raton) esta en el PIC esclavo: desenmascarar bit 4
    let mask2 = unsafe { inb(0xA1) } & !0x10;
    unsafe { outb(0xA1, mask2); }

    // Log config final
    controller_cmd(0x20);
    let cfg = read_data().unwrap_or(0xFF);
    use core::fmt::Write;
    let mut sp = crate::arch::serial::SerialPort::com1();
    let _ = write!(sp, "[PS2] init ok cfg={:02X} pic1={:02X}\n", cfg, unsafe{inb(0x21)});
}
