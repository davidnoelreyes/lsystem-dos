//! Subsystem DOS del Hito 2: registros, IDT/INT 21h, MCB, PSP y despacho.

pub mod emu86;
pub mod cpu386;
pub mod le_loader;
pub mod extmem;
pub mod djgpp_pm;
pub mod fdos_kernel;
pub mod freecom;
pub mod int21;
pub mod mcb;
pub mod psp;
pub mod regs;

pub use int21::{init, selftest, take_console, console_mut, for_each_root_entry, for_each_cwd_entry, cwd_is_root, cwd_display, chdir_simple, read_file_cwd, read_file_cwd_at, mkdir_cwd, rmdir_cwd, del_cwd, del_pattern_cwd, write_text_cwd, rename_cwd, copy_cwd, copy_pattern_cwd, name_matches, init_ntfs, ntfs_available, for_each_ntfs_root_entry, read_ntfs_root_file, set_rtc_datetime, gui_capture_start, gui_capture_take};
pub use emu86::{run_com, run_exe, run_dos_image};

/// Entrada real del stub assembler `dos/int21.asm`.
///
/// # Invariantes
/// El puntero lo construye el propio stub a partir de su marco de interrupcion;
/// apunta a 88 bytes de memoria del kernel alineados a 8. El kernel es
/// monoprocero y las interrupciones de hardware estan deshabilitadas.
#[no_mangle]
pub extern "C" fn rust_int21_handler(regs: *mut regs::Regs) {
    unsafe { int21::dispatch(&mut *regs) }
}
