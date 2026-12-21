//! Gestor de memoria convencional simulada con MCB (estilo `memmgr.c` de
//! FDOS/kernel). Se usa para INT 21h/48h, 49h y 4Ah.

use core::ptr::{read_unaligned, write_unaligned};

pub const MCB_HEADER_PARAS: u16 = 1;
pub const MCB_ARENA_SIZE: usize = 64 * 1024;
const ARENA_PARAS: u16 = (MCB_ARENA_SIZE / 16) as u16;

#[repr(C)]
#[derive(Clone, Copy)]
struct Mcb {
    m_type: u8,
    m_psp: u16,
    m_size: u16,
    m_name: [u8; 8],
}

impl Mcb {
    fn as_bytes(self) -> [u8; 16] {
        let mut b = [0u8; 16];
        b[0] = self.m_type;
        b[1..3].copy_from_slice(&self.m_psp.to_le_bytes());
        b[3..5].copy_from_slice(&self.m_size.to_le_bytes());
        b[8..16].copy_from_slice(&self.m_name);
        b
    }

    fn from_bytes(b: [u8; 16]) -> Self {
        let mut name = [0u8; 8];
        name.copy_from_slice(&b[8..16]);
        Self {
            m_type: b[0],
            m_psp: u16::from_le_bytes([b[1], b[2]]),
            m_size: u16::from_le_bytes([b[3], b[4]]),
            m_name: name,
        }
    }
}

/// Arena plana de 64 KiB; el segmento devuelto por 48h es un indice de
/// parrafo dentro de esta arena (la direccion lineal real sera `base + seg*16`
/// cuando el Hito 4 integre el emulador 8086).
pub struct McbArena {
    mem: [u8; MCB_ARENA_SIZE],
}

impl McbArena {
    pub const fn new() -> Self {
        Self {
            mem: [0; MCB_ARENA_SIZE],
        }
    }

    fn mcb_ptr(&mut self, mcb_seg: u16) -> *mut Mcb {
        unsafe { self.mem.as_mut_ptr().add(mcb_seg as usize * 16) as *mut Mcb }
    }

    fn read(&self, mcb_seg: u16) -> Mcb {
        assert!(mcb_seg < ARENA_PARAS);
        unsafe {
            let ptr = self.mem.as_ptr().add(mcb_seg as usize * 16) as *const Mcb;
            Mcb::from_bytes(read_unaligned(ptr as *const [u8; 16]))
        }
    }

    fn write(&mut self, mcb_seg: u16, m: Mcb) {
        assert!(mcb_seg < ARENA_PARAS);
        unsafe { write_unaligned(self.mcb_ptr(mcb_seg) as *mut [u8; 16], m.as_bytes()) };
    }

    /// Inicializa la cadena con un unico bloque libre final (`'Z'`).
    pub fn init(&mut self) {
        let m = Mcb {
            m_type: b'Z',
            m_psp: 0,
            m_size: ARENA_PARAS - MCB_HEADER_PARAS,
            m_name: *b"DOSHITO2",
        };
        self.write(0, m);
    }

    /// First-fit: devuelve el segmento de datos del bloque asignado.
    pub fn alloc(&mut self, paras: u16, psp: u16) -> Option<u16> {
        if paras == 0 {
            return None;
        }
        let mut cur = 0u16;
        loop {
            let m = self.read(cur);
            if m.m_psp == 0 && m.m_size >= paras {
                let data_seg = cur + MCB_HEADER_PARAS;
                let remaining = m.m_size - paras;
                if remaining > MCB_HEADER_PARAS {
                    // Dividir el bloque: el resto conserva el tipo original
                    // (`'Z'` solo cuando era el ultimo de la cadena).
                    let tail_seg = cur + MCB_HEADER_PARAS + paras;
                    let tail = Mcb {
                        m_type: m.m_type,
                        m_psp: 0,
                        m_size: remaining - MCB_HEADER_PARAS,
                        m_name: *b"        ",
                    };
                    self.write(tail_seg, tail);
                    let mut used = m;
                    used.m_type = b'M';
                    used.m_psp = psp;
                    used.m_size = paras;
                    used.m_name = *b"DOSBLOCK";
                    self.write(cur, used);
                } else {
                    let mut used = m;
                    used.m_type = b'M';
                    used.m_psp = psp;
                    self.write(cur, used);
                }
                return Some(data_seg);
            }
            if m.m_type == b'Z' {
                break;
            }
            cur = cur
                .checked_add(MCB_HEADER_PARAS)
                .and_then(|v| v.checked_add(m.m_size))?;
        }
        None
    }

    /// Libera el bloque cuyo segmento de datos es `data_seg` (valor devuelto
    /// por `alloc`). Devuelve `false` si el segmento no es valido.
    pub fn free(&mut self, data_seg: u16) -> bool {
        if data_seg == 0 || data_seg >= ARENA_PARAS {
            return false;
        }
        let mcb_seg = data_seg - MCB_HEADER_PARAS;
        let mut m = self.read(mcb_seg);
        // Un MCB con psp=0 ya esta libre.
        if m.m_psp == 0 {
            return false;
        }
        m.m_psp = 0;
        self.write(mcb_seg, m);
        self.coalesce();
        true
    }

    /// Redimensiona un bloque. Devuelve `false` si no se puede (INT 21h/4Ah
    /// senalaria error 0x08 con CF=1).
    pub fn resize(&mut self, data_seg: u16, new_paras: u16) -> bool {
        if data_seg == 0 || new_paras == 0 || data_seg >= ARENA_PARAS {
            return false;
        }
        let mcb_seg = data_seg - MCB_HEADER_PARAS;
        let mut m = self.read(mcb_seg);
        if m.m_psp == 0 {
            return false;
        }
        if new_paras < m.m_size {
            let tail_seg = mcb_seg + MCB_HEADER_PARAS + new_paras;
            let remaining = m.m_size - new_paras - MCB_HEADER_PARAS;
            let tail = Mcb {
                m_type: m.m_type,
                m_psp: 0,
                m_size: remaining,
                m_name: *b"        ",
            };
            self.write(tail_seg, tail);
            m.m_size = new_paras;
            self.write(mcb_seg, m);
            self.coalesce();
            return true;
        }
        if new_paras == m.m_size {
            return true;
        }

        // Crecer: solo se permite comiendo el MCB libre inmediatamente posterior.
        let next = mcb_seg + MCB_HEADER_PARAS + m.m_size;
        if next >= ARENA_PARAS {
            return false;
        }
        let n = self.read(next);
        if n.m_psp != 0 {
            return false; // el vecino esta ocupado
        }
        let available = MCB_HEADER_PARAS + n.m_size; // cabecera + datos del vecino
        let consumed = (new_paras - m.m_size) as usize;
        if consumed > available as usize {
            return false;
        }

        // Si sobra espacio tras el bloque crecido, dejamos ahi un MCB libre;
        // si se consumedo el vecino completo, heredamos su tipo (incluido 'Z').
        let tail = if available as usize - consumed > MCB_HEADER_PARAS as usize {
            let leftover = available - consumed as u16 - MCB_HEADER_PARAS;
            Some((
                next + consumed as u16,
                Mcb {
                    m_type: n.m_type,
                    m_psp: 0,
                    m_size: leftover,
                    m_name: *b"        ",
                },
            ))
        } else {
            None
        };

        let mut grown = m;
        grown.m_size = if tail.is_some() {
            new_paras
        } else {
            m.m_size + available
        };
        if tail.is_none() && n.m_type == b'Z' {
            grown.m_type = b'Z';
        }
        self.write(mcb_seg, grown);
        if let Some((seg, t)) = tail {
            self.write(seg, t);
        }
        self.coalesce();
        true
    }

    /// Bloque libre mas grande, en parrafos (INT 21h/48h con BX=0xFFFF).
    pub fn largest(&self) -> u16 {
        let mut cur = 0u16;
        let mut best = 0u16;
        loop {
            let m = self.read(cur);
            if m.m_psp == 0 && m.m_size > best {
                best = m.m_size;
            }
            if m.m_type == b'Z' {
                break;
            }
            match cur.checked_add(MCB_HEADER_PARAS).and_then(|v| v.checked_add(m.m_size)) {
                Some(next) if next < ARENA_PARAS => cur = next,
                _ => break,
            }
        }
        best
    }

    /// Fusiona MCB libres contiguos conservando el MCB final `'Z'`.
    fn coalesce(&mut self) {
        let mut cur = 0u16;
        loop {
            let m = self.read(cur);
            let next = match cur.checked_add(MCB_HEADER_PARAS).and_then(|v| v.checked_add(m.m_size)) {
                Some(n) if n < ARENA_PARAS => n,
                _ => break,
            };
            let n = self.read(next);
            if m.m_psp == 0 && n.m_psp == 0 {
                let mut merged = m;
                merged.m_size = m.m_size + MCB_HEADER_PARAS + n.m_size;
                // Si el vecino era el ultimo bloque, la cadena fusionada
                // hereda el centinela 'Z'.
                if n.m_type == b'Z' {
                    merged.m_type = b'Z';
                }
                self.write(cur, merged);
                continue;
            }
            if m.m_type == b'Z' {
                break;
            }
            cur = next;
        }
    }
}
