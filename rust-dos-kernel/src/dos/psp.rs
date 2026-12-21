//! Bloque de entorno de programa (PSP) minimo, equivalente a `hdr/process.h`
//! y `new_psp` de `task.c` en FDOS/kernel. El PSP completo se construira en
//! el Hito 4 junto con el cargador `.COM`/`.EXE`.

pub const PSP_SIZE: usize = 256;

#[repr(C)]
pub struct Psp {
    /// Vector de termination (INT 20h emulation).
    pub p_exit: [u8; 2],
    /// Final del segmento del programa, en parrafos.
    pub p_seg_end: u16,
    /// Reservado / vector de Ctrl-Break.
    pub p_break: [u8; 2],
    /// Codigo de retorno de INT 21h/4Dh.
    pub p_return_code: u16,
    /// Numero de handle de fichero mas alto (20 permitidos).
    pub p_max_handle: u8,
    /// Segmento del PSP padre.
    pub p_parent: u16,
    /// Tabla de 20 handles (0xFF = libre).
    pub p_handles: [u8; 20],
    /// Segmento del bloque de entorno.
    pub p_env_seg: u16,
    /// Direccion del DTA (offset:segment).
    pub p_dta: [u8; 4],
    /// Cola de comandos: longitud + hasta 126 bytes.
    pub p_cmd_len: u8,
    pub p_cmd_tail: [u8; 127],
}

impl Psp {
    pub const fn new() -> Self {
        Self {
            p_exit: [0xCD, 0x20], // int 20h
            p_seg_end: 0xFFFF,
            p_break: [0, 0],
            p_return_code: 0,
            p_max_handle: 20,
            p_parent: 0,
            p_handles: [0xFF; 20],
            p_env_seg: 0,
            p_dta: [0; 4],
            p_cmd_len: 0,
            p_cmd_tail: [0; 127],
        }
    }
}
