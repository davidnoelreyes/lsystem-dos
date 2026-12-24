//! Helpers de decodificación ModRM/SIB (no_std).
//! (La decodificación principal vive en exec386.rs; este módulo expone tipos base.)

#[derive(Clone, Copy, Debug, Default)]
pub struct ModRM {
    pub modb: u8,
    pub reg: u8,
    pub rm: u8,
}

#[inline]
pub fn modrm(b: u8) -> ModRM {
    ModRM { modb: (b >> 6) & 3, reg: (b >> 3) & 7, rm: b & 7 }
}
