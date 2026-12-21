//! Parser FAT12 / FAT16 / FAT32 en Rust `no_std`, inspirado en la logica de
//! `fatfs.c`, `fatdir.c`, `fattab.c` y `hdr/fat.h` de FDOS/kernel.
//!
//! Hito 1: montaje del volumen, lectura de entradas FAT (12/16/32 bits),
//! recorrido de cadenas de clusters y enumeracion del directorio raiz
//! (incluyendo nombres largos VFAT / LFN).

use crate::fs::BlockDevice;
use core::fmt;

pub const ATTR_READ_ONLY: u8 = 0x01;
pub const ATTR_HIDDEN: u8 = 0x02;
pub const ATTR_SYSTEM: u8 = 0x04;
pub const ATTR_VOLUME_ID: u8 = 0x08;
pub const ATTR_DIRECTORY: u8 = 0x10;
pub const ATTR_ARCHIVE: u8 = 0x20;
pub const ATTR_LFN: u8 = 0x0F;

pub const LFN_MAX: usize = 260;
const LFN_ENTRY_MAX: usize = 20; // 20 * 13 = 260 caracteres UTF-16

// Hora/fecha DOS grabadas en las entradas creadas por el Hito 2:
// 03:50:00, 17/12/2026 (base 1980).
const DOS_TIME: u16 = 0x1A40;
const DOS_DATE: u16 = 0x5D91;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum FatType {
    Fat12,
    Fat16,
    Fat32,
}

impl FatType {
    pub fn as_str(self) -> &'static str {
        match self {
            FatType::Fat12 => "FAT12",
            FatType::Fat16 => "FAT16",
            FatType::Fat32 => "FAT32",
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub enum FatError {
    Io(&'static str),
    Invalid(&'static str),
    Corrupt(&'static str),
}

impl fmt::Display for FatError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            FatError::Io(m) => write!(f, "E/S: {}", m),
            FatError::Invalid(m) => write!(f, "BPB invalido: {}", m),
            FatError::Corrupt(m) => write!(f, "FAT corrupta: {}", m),
        }
    }
}

impl From<&'static str> for FatError {
    fn from(m: &'static str) -> Self {
        FatError::Io(m)
    }
}

#[inline]
fn le16(buf: &[u8], off: usize) -> u16 {
    u16::from_le_bytes([buf[off], buf[off + 1]])
}

#[inline]
fn le32(buf: &[u8], off: usize) -> u32 {
    u32::from_le_bytes([buf[off], buf[off + 1], buf[off + 2], buf[off + 3]])
}

/// Parametros derivados del BIOS Parameter Block.
#[derive(Clone, Copy, Debug)]
pub struct Bpb {
    pub bytes_per_sector: u16,
    pub sectors_per_cluster: u8,
    pub reserved_sectors: u16,
    pub num_fats: u8,
    pub root_entry_count: u16,
    pub total_sectors: u32,
    pub fat_size_sectors: u32,
    pub root_dir_sectors: u32,
    pub first_data_sector: u32,
    pub root_cluster: u32,
    pub cluster_count: u32,
}

impl Bpb {
    fn parse(boot: &[u8; 512]) -> Result<(Bpb, FatType), FatError> {
        if boot[510] != 0x55 || boot[511] != 0xAA {
            return Err(FatError::Invalid("falta la firma 0x55AA"));
        }

        let bytes_per_sector = le16(boot, 11);
        let sectors_per_cluster = boot[13];
        let reserved_sectors = le16(boot, 14);
        let num_fats = boot[16];
        let root_entry_count = le16(boot, 17);
        let total16 = le16(boot, 19);
        let fat16 = le16(boot, 22);
        let total32 = le32(boot, 32);
        let fat32 = le32(boot, 36);
        let root_cluster = le32(boot, 44);

        if bytes_per_sector != 512 {
            return Err(FatError::Invalid("bytes_per_sector distinto de 512"));
        }
        if sectors_per_cluster == 0 || !sectors_per_cluster.is_power_of_two() {
            return Err(FatError::Invalid("sectors_per_cluster no es potencia de 2"));
        }
        if reserved_sectors == 0 || num_fats == 0 || num_fats > 4 {
            return Err(FatError::Invalid("reserved_sectors/num_fats fuera de rango"));
        }

        let fat_size_sectors = if fat16 != 0 { fat16 as u32 } else { fat32 };
        if fat_size_sectors == 0 {
            return Err(FatError::Invalid("tamano de FAT nulo"));
        }

        let total_sectors = if total16 != 0 { total16 as u32 } else { total32 };
        if total_sectors == 0 {
            return Err(FatError::Invalid("total_sectors nulo"));
        }

        let root_dir_sectors =
            ((root_entry_count as u32) * 32 + (bytes_per_sector as u32 - 1)) / bytes_per_sector as u32;

        let fat_area = (num_fats as u32)
            .checked_mul(fat_size_sectors)
            .ok_or(FatError::Invalid("desbordamiento en area FAT"))?;
        let first_data_sector = (reserved_sectors as u32)
            .checked_add(fat_area)
            .and_then(|v| v.checked_add(root_dir_sectors))
            .ok_or(FatError::Invalid("desbordamiento en first_data_sector"))?;

        if first_data_sector >= total_sectors {
            return Err(FatError::Invalid("first_data_sector >= total_sectors"));
        }
        let data_sectors = total_sectors - first_data_sector;
        let cluster_count = data_sectors / sectors_per_cluster as u32;

        let kind = if cluster_count < 4085 {
            FatType::Fat12
        } else if cluster_count < 65525 {
            FatType::Fat16
        } else {
            FatType::Fat32
        };

        match kind {
            FatType::Fat32 => {
                if root_entry_count != 0 {
                    return Err(FatError::Invalid("FAT32 con root_entry_count != 0"));
                }
                if root_cluster < 2 || root_cluster >= cluster_count + 2 {
                    return Err(FatError::Invalid("root_cluster fuera de rango"));
                }
            }
            _ => {
                if root_entry_count == 0 || root_dir_sectors == 0 {
                    return Err(FatError::Invalid("FAT12/16 sin directorio raiz fijo"));
                }
            }
        }

        Ok((
            Bpb {
                bytes_per_sector,
                sectors_per_cluster,
                reserved_sectors,
                num_fats,
                root_entry_count,
                total_sectors,
                fat_size_sectors,
                root_dir_sectors,
                first_data_sector,
                root_cluster,
                cluster_count,
            },
            kind,
        ))
    }
}

/// Entrada de directorio FAT (nombre 8.3 + nombre largo opcional).
#[derive(Clone, Copy)]
pub struct DirEntry {
    pub name83: [u8; 11],
    pub attr: u8,
    pub first_cluster: u32,
    pub size: u32,
    /// Nombre largo UTF-16 descodificado de las entradas VFAT (si existe).
    pub lfn: [u16; LFN_MAX],
    pub lfn_len: usize,
    /// Directorio que contiene la entrada (`None` = raiz fija FAT12/16).
    pub dir_cluster: Option<u32>,
    /// Sector logico y desplazamiento del slot de 32 bytes, para poder
    /// actualizar/borrar la entrada sin reescribir todo el directorio.
    pub slot_lba: u32,
    pub slot_offset: usize,
}

impl DirEntry {
    pub fn is_dir(&self) -> bool {
        self.attr & ATTR_DIRECTORY != 0
    }

    pub fn is_volume_label(&self) -> bool {
        self.attr & ATTR_VOLUME_ID != 0
    }

    pub fn is_read_only(&self) -> bool {
        self.attr & ATTR_READ_ONLY != 0
    }

    pub fn is_hidden(&self) -> bool {
        self.attr & ATTR_HIDDEN != 0
    }

    pub fn is_system(&self) -> bool {
        self.attr & ATTR_SYSTEM != 0
    }

    pub fn is_archive(&self) -> bool {
        self.attr & ATTR_ARCHIVE != 0
    }

    /// Nombre 8.3 formateado como `NOMBRE.EXT` en un buffer ASCII.
    pub fn short_name(&self) -> ([u8; 12], usize) {
        let mut out = [0u8; 12];
        let mut len = 0usize;
        let mut name_end = 8usize;
        while name_end > 0 && self.name83[name_end - 1] == b' ' {
            name_end -= 1;
        }
        for i in 0..name_end {
            // 0x05 como primer byte representa 0xE5 literal en FAT; se muestra '?'
            let b = self.name83[i];
            out[len] = if b >= 0x20 && b <= 0x7E { b } else { b'?' };
            len += 1;
        }
        let mut ext_end = 3usize;
        while ext_end > 0 && self.name83[8 + ext_end - 1] == b' ' {
            ext_end -= 1;
        }
        if ext_end > 0 {
            out[len] = b'.';
            len += 1;
            for i in 0..ext_end {
                let b = self.name83[8 + i];
                out[len] = if b >= 0x20 && b <= 0x7E { b } else { b'?' };
                len += 1;
            }
        }
        (out, len)
    }
}

impl fmt::Display for DirEntry {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.lfn_len > 0 {
            let mut buf = [0u8; LFN_MAX];
            let mut len = 0usize;
            for i in 0..self.lfn_len {
                let unit = self.lfn[i];
                let ch = if (0x20..=0x7E).contains(&unit) {
                    unit as u8
                } else {
                    b'?'
                };
                buf[len] = ch;
                len += 1;
            }
            let s = core::str::from_utf8(&buf[..len]).unwrap_or("?");
            f.pad(s)
        } else {
            let (buf, len) = self.short_name();
            let s = core::str::from_utf8(&buf[..len]).unwrap_or("?");
            f.pad(s)
        }
    }
}

/// Estado de ensamblado de entradas LFN (pueden estar repartidas entre
/// sectores y clusters del directorio).
struct LfnState {
    chars: [u16; LFN_MAX],
    max_seq: usize,
}

impl LfnState {
    const fn new() -> Self {
        Self {
            chars: [0; LFN_MAX],
            max_seq: 0,
        }
    }

    fn reset(&mut self) {
        self.max_seq = 0;
    }

    fn feed(&mut self, slot: &[u8; 32]) {
        let ordinal = slot[0];
        // 0x40 marca la primera entrada fisica de la secuencia (mayor numero).
        if ordinal & 0x40 != 0 {
            self.reset();
        }
        let seq = (ordinal & 0x1F) as usize;
        if seq == 0 || seq > LFN_ENTRY_MAX {
            self.reset();
            return;
        }
        let base = (seq - 1) * 13;
        const OFFSETS: [usize; 13] = [1, 3, 5, 7, 9, 14, 16, 18, 20, 22, 24, 28, 30];
        for (k, &off) in OFFSETS.iter().enumerate() {
            self.chars[base + k] = u16::from_le_bytes([slot[off], slot[off + 1]]);
        }
        if seq > self.max_seq {
            self.max_seq = seq;
        }
    }

    /// Extrae el nombre acumulado; devuelve su longitud en unidades UTF-16.
    fn take(&mut self, out: &mut [u16; LFN_MAX]) -> usize {
        let total = (self.max_seq * 13).min(LFN_MAX);
        let mut len = 0usize;
        for i in 0..total {
            let unit = self.chars[i];
            if unit == 0x0000 || unit == 0xFFFF {
                break;
            }
            out[i] = unit;
            len = i + 1;
        }
        self.max_seq = 0;
        len
    }
}

/// Volumen FAT montado sobre un `BlockDevice`.
pub struct FatFs<D: BlockDevice> {
    dev: D,
    bpb: Bpb,
    kind: FatType,
    /// Pista para la busqueda del siguiente cluster libre (evita escanear
    /// toda la FAT en cada creacion de fichero).
    next_free_hint: u32,
}

impl<D: BlockDevice> FatFs<D> {
    /// Lee el sector 0 y valida el BPB.
    pub fn mount(mut dev: D) -> Result<Self, FatError> {
        let mut boot = [0u8; 512];
        dev.read_sector(0, &mut boot)?;
        let (bpb, kind) = Bpb::parse(&boot)?;
        Ok(Self {
            dev,
            bpb,
            kind,
            next_free_hint: 2,
        })
    }

    pub fn kind(&self) -> FatType {
        self.kind
    }

    pub fn bpb(&self) -> &Bpb {
        &self.bpb
    }

    pub fn device(&self) -> &D {
        &self.dev
    }

    pub fn device_mut(&mut self) -> &mut D {
        &mut self.dev
    }

    /// Lee `out.len()` bytes a partir de un desplazamiento absoluto del volumen
    /// (en bytes), atravesando limites de sector.
    fn read_fs_bytes(&mut self, byte_offset: u64, out: &mut [u8]) -> Result<(), FatError> {
        let mut done = 0usize;
        let mut sector = [0u8; 512];
        while done < out.len() {
            let off = byte_offset + done as u64;
            let lba = off / 512;
            let in_sector = (off % 512) as usize;
            let chunk = core::cmp::min(out.len() - done, 512 - in_sector);
            self.dev.read_sector(lba, &mut sector)?;
            out[done..done + chunk].copy_from_slice(&sector[in_sector..in_sector + chunk]);
            done += chunk;
        }
        Ok(())
    }

    fn fat_byte_offset(&self) -> u64 {
        (self.bpb.reserved_sectors as u64) * 512
    }

    /// Devuelve el valor crudo de la entrada FAT del cluster indicado.
    fn raw_fat_entry(&mut self, cluster: u32) -> Result<u32, FatError> {
        let base = self.fat_byte_offset();
        let fat_bytes = (self.bpb.fat_size_sectors as u64) * 512;
        match self.kind {
            FatType::Fat12 => {
                let off = base + (cluster as u64) + (cluster as u64) / 2;
                if off + 2 > base + fat_bytes {
                    return Err(FatError::Corrupt("entrada FAT12 fuera de la tabla"));
                }
                let mut raw = [0u8; 2];
                self.read_fs_bytes(off, &mut raw)?;
                let word = u16::from_le_bytes(raw) as u32;
                let shift = if cluster & 1 != 0 { 4 } else { 0 };
                Ok((word >> shift) & 0x0FFF)
            }
            FatType::Fat16 => {
                let off = base + (cluster as u64) * 2;
                if off + 2 > base + fat_bytes {
                    return Err(FatError::Corrupt("entrada FAT16 fuera de la tabla"));
                }
                let mut raw = [0u8; 2];
                self.read_fs_bytes(off, &mut raw)?;
                Ok(u16::from_le_bytes(raw) as u32)
            }
            FatType::Fat32 => {
                let off = base + (cluster as u64) * 4;
                if off + 4 > base + fat_bytes {
                    return Err(FatError::Corrupt("entrada FAT32 fuera de la tabla"));
                }
                let mut raw = [0u8; 4];
                self.read_fs_bytes(off, &mut raw)?;
                Ok(u32::from_le_bytes(raw) & 0x0FFF_FFFF)
            }
        }
    }

    /// Siguiente cluster de la cadena, o `None` si es fin de cadena (EOC).
    pub fn next_cluster(&mut self, cluster: u32) -> Result<Option<u32>, FatError> {
        if cluster < 2 || cluster >= self.bpb.cluster_count + 2 {
            return Err(FatError::Corrupt("cluster fuera de rango"));
        }
        let raw = self.raw_fat_entry(cluster)?;
        let (eoc, bad, max) = match self.kind {
            FatType::Fat12 => (0x0FF8u32, 0x0FF7u32, self.bpb.cluster_count + 2),
            FatType::Fat16 => (0xFFF8u32, 0xFFF7u32, self.bpb.cluster_count + 2),
            FatType::Fat32 => (0x0FFF_FFF8u32, 0x0FFF_FFF7u32, self.bpb.cluster_count + 2),
        };
        if raw >= eoc {
            return Ok(None);
        }
        if raw == bad {
            return Err(FatError::Corrupt("cluster marcado como defectuoso"));
        }
        if raw < 2 || raw >= max {
            return Err(FatError::Corrupt("entrada FAT fuera de rango"));
        }
        Ok(Some(raw))
    }

    /// LBA del primer sector del cluster.
    pub fn cluster_to_lba(&self, cluster: u32) -> Result<u32, FatError> {
        if cluster < 2 || cluster >= self.bpb.cluster_count + 2 {
            return Err(FatError::Corrupt("cluster fuera de rango"));
        }
        let lba = self.bpb.first_data_sector
            + (cluster - 2) * (self.bpb.sectors_per_cluster as u32);
        Ok(lba)
    }

    fn lba_for_root_sector(&self, sector: u32) -> u32 {
        (self.bpb.reserved_sectors as u32)
            + (self.bpb.num_fats as u32) * self.bpb.fat_size_sectors
            + sector
    }

    /// En FAT32 el directorio raiz no es un area fija sino una cadena de
    /// clusters que empieza en `root_cluster`. Normalizamos `None` (raiz
    /// logica, como la usa el subsistema DOS) a `Some(root_cluster)` para que
    /// todas las operaciones de directorio compartan el mismo codigo.
    #[inline]
    fn normalize_dir(&self, dir: Option<u32>) -> Option<u32> {
        if dir.is_none() && self.kind == FatType::Fat32 {
            Some(self.bpb.root_cluster)
        } else {
            dir
        }
    }

    /// Recorre el directorio indicado (`None` = raiz fija de FAT12/16,
    /// `Some(cluster)` = directorio almacenado como cadena de clusters) y llama
    /// a `cb` por cada entrada util. Devuelve cuantas entradas se entregaron.
    pub fn for_each_dir_entry<F>(&mut self, dir: Option<u32>, mut cb: F) -> Result<usize, FatError>
    where
        F: FnMut(&DirEntry),
    {
        let dir = self.normalize_dir(dir);
        let mut lfn = LfnState::new();
        let mut sector = [0u8; 512];
        let mut count = 0usize;

        match dir {
            None => {
                for s in 0..self.bpb.root_dir_sectors {
                    let lba = self.lba_for_root_sector(s);
                    self.dev.read_sector(lba as u64, &mut sector)?;
                    let (eod, added) = Self::scan_dir_sector(
                        &sector,
                        &mut lfn,
                        self.kind == FatType::Fat32,
                        None,
                        lba,
                        &mut cb,
                    );
                    count += added;
                    if eod {
                        return Ok(count);
                    }
                }
            }
            Some(cluster) => {
                let mut guard = 0u32;
                let mut current = cluster;
                loop {
                    guard += 1;
                    if guard > self.bpb.cluster_count + 2 {
                        return Err(FatError::Corrupt("bucle en la cadena del directorio"));
                    }
                    let base_lba = self.cluster_to_lba(current)?;
                    for s in 0..self.bpb.sectors_per_cluster as u32 {
                        let lba = base_lba + s;
                        self.dev.read_sector(lba as u64, &mut sector)?;
                        let (eod, added) = Self::scan_dir_sector(
                            &sector,
                            &mut lfn,
                            true,
                            Some(current),
                            lba,
                            &mut cb,
                        );
                        count += added;
                        if eod {
                            return Ok(count);
                        }
                    }
                    match self.next_cluster(current)? {
                        Some(next) => current = next,
                        None => break,
                    }
                }
            }
        }
        Ok(count)
    }

    /// Atajo para el directorio raiz (api del Hito 1, conservada).
    pub fn for_each_root_entry<F>(&mut self, cb: F) -> Result<usize, FatError>
    where
        F: FnMut(&DirEntry),
    {
        self.for_each_dir_entry(None, cb)
    }

    /// Procesa un sector de directorio (16 entradas de 32 bytes).
    /// Devuelve `(fin_de_directorio, entradas_entregadas)`.
    fn scan_dir_sector<F>(
        sector: &[u8; 512],
        lfn: &mut LfnState,
        fat32: bool,
        dir: Option<u32>,
        lba: u32,
        cb: &mut F,
    ) -> (bool, usize)
    where
        F: FnMut(&DirEntry),
    {
        let mut added = 0usize;
        for i in 0..16 {
            let off = i * 32;
            let mut slot = [0u8; 32];
            slot.copy_from_slice(&sector[off..off + 32]);
            let first = slot[0];

            if first == 0x00 {
                lfn.reset();
                return (true, added);
            }
            if first == 0xE5 {
                // Entrada borrada: invalida cualquier LFN previo pendiente.
                lfn.reset();
                continue;
            }

            let attr = slot[11];
            if attr == ATTR_LFN {
                lfn.feed(&slot);
                continue;
            }

            let mut entry = DirEntry {
                name83: [0u8; 11],
                attr,
                first_cluster: 0,
                size: 0,
                lfn: [0u16; LFN_MAX],
                lfn_len: 0,
                dir_cluster: dir,
                slot_lba: lba,
                slot_offset: off,
            };
            entry.name83.copy_from_slice(&slot[0..11]);
            let hi = if fat32 {
                le16(&slot, 20) as u32
            } else {
                0
            };
            let lo = le16(&slot, 26) as u32;
            entry.first_cluster = (hi << 16) | lo;
            entry.size = le32(&slot, 28);
            entry.lfn_len = lfn.take(&mut entry.lfn);

            if entry.attr & ATTR_VOLUME_ID != 0 {
                continue;
            }
            if entry.name83[0] == b' ' {
                continue;
            }

            cb(&entry);
            added += 1;
        }
        (false, added)
    }

    // -------------------------------------------------------------------------
    // Hito 2: escritura en FAT, asignacion de clusters y operaciones de fichero
    // -------------------------------------------------------------------------

    #[inline]
    fn eoc_marker(&self) -> u32 {
        match self.kind {
            FatType::Fat12 => 0x0FFF,
            FatType::Fat16 => 0xFFFF,
            FatType::Fat32 => 0x0FFF_FFFF,
        }
    }

    /// Escritura parcial en el volumen conLECTURA-modificacion-escritura del
    /// sector, para no pisar los bytes vecinos.
    fn write_fs_bytes(&mut self, byte_offset: u64, data: &[u8]) -> Result<(), FatError> {
        let mut done = 0usize;
        let mut sector = [0u8; 512];
        while done < data.len() {
            let off = byte_offset + done as u64;
            let lba = off / 512;
            let in_sector = (off % 512) as usize;
            let chunk = core::cmp::min(data.len() - done, 512 - in_sector);
            self.dev.read_sector(lba, &mut sector)?;
            sector[in_sector..in_sector + chunk].copy_from_slice(&data[done..done + chunk]);
            self.dev.write_sector(lba, &sector)?;
            done += chunk;
        }
        Ok(())
    }

    /// Escribe la entrada FAT de `cluster` en **todas** las copias de la FAT.
    fn set_fat_entry(&mut self, cluster: u32, value: u32) -> Result<(), FatError> {
        let max = self.bpb.cluster_count + 2;
        if cluster < 2 || cluster >= max {
            return Err(FatError::Corrupt("cluster fuera de rango al escribir FAT"));
        }
        let fat_bytes = (self.bpb.fat_size_sectors as u64) * 512;
        for index in 0..self.bpb.num_fats as u64 {
            let base = (self.bpb.reserved_sectors as u64) * 512 + index * fat_bytes;
            match self.kind {
                FatType::Fat12 => {
                    let off = base + cluster as u64 + (cluster as u64) / 2;
                    if off + 2 > base + fat_bytes {
                        return Err(FatError::Corrupt("entrada FAT12 fuera de la tabla"));
                    }
                    let mut raw = [0u8; 2];
                    self.read_fs_bytes(off, &mut raw)?;
                    let word = u16::from_le_bytes(raw);
                    let v = value as u16 & 0x0FFF;
                    let new = if cluster & 1 == 0 {
                        (word & 0xF000) | v
                    } else {
                        (word & 0x000F) | (v << 4)
                    };
                    self.write_fs_bytes(off, &new.to_le_bytes())?;
                }
                FatType::Fat16 => {
                    let off = base + (cluster as u64) * 2;
                    if off + 2 > base + fat_bytes {
                        return Err(FatError::Corrupt("entrada FAT16 fuera de la tabla"));
                    }
                    self.write_fs_bytes(off, &(value as u16).to_le_bytes())?;
                }
                FatType::Fat32 => {
                    let off = base + (cluster as u64) * 4;
                    if off + 4 > base + fat_bytes {
                        return Err(FatError::Corrupt("entrada FAT32 fuera de la tabla"));
                    }
                    let mut raw = [0u8; 4];
                    self.read_fs_bytes(off, &mut raw)?;
                    let old = u32::from_le_bytes(raw);
                    let new = (old & 0xF000_0000) | (value & 0x0FFF_FFFF);
                    self.write_fs_bytes(off, &new.to_le_bytes())?;
                }
            }
        }
        Ok(())
    }

    /// Busca y reserva un cluster libre, marcandolo como fin de cadena.
    pub fn alloc_cluster(&mut self) -> Result<u32, FatError> {
        let max = self.bpb.cluster_count + 2;
        let start = core::cmp::max(2, core::cmp::min(self.next_free_hint, max - 1));
        let marker = self.eoc_marker();

        for c in start..max {
            if self.raw_fat_entry(c)? == 0 {
                self.set_fat_entry(c, marker)?;
                self.next_free_hint = if c + 1 >= max { 2 } else { c + 1 };
                return Ok(c);
            }
        }
        for c in 2..start {
            if self.raw_fat_entry(c)? == 0 {
                self.set_fat_entry(c, marker)?;
                self.next_free_hint = if c + 1 >= max { 2 } else { c + 1 };
                return Ok(c);
            }
        }
        Err(FatError::Corrupt("no quedan clusters libres en la FAT"))
    }

    /// Libera toda la cadena de clusters de un fichero/directorio.
    pub fn free_chain(&mut self, first: u32) -> Result<(), FatError> {
        if first == 0 {
            return Ok(());
        }
        let mut cluster = first;
        let mut guard = 0u32;
        loop {
            guard += 1;
            if guard > self.bpb.cluster_count + 2 {
                return Err(FatError::Corrupt("bucle liberando cadena FAT"));
            }
            let next = self.next_cluster(cluster)?;
            self.set_fat_entry(cluster, 0)?;
            match next {
                Some(n) => cluster = n,
                None => break,
            }
        }
        Ok(())
    }

    /// Lee datos de un fichero a partir de un desplazamiento.
    pub fn read_file(
        &mut self,
        entry: &DirEntry,
        offset: u32,
        out: &mut [u8],
    ) -> Result<usize, FatError> {
        if offset >= entry.size || entry.first_cluster < 2 {
            return Ok(0);
        }
        let wanted = core::cmp::min(out.len() as u32, entry.size - offset) as usize;
        let cluster_bytes = (self.bpb.sectors_per_cluster as u32) * 512;
        let mut cluster = entry.first_cluster;
        let mut pos = offset;
        let mut done = 0usize;
        let mut sector = [0u8; 512];

        while done < wanted {
            while pos >= cluster_bytes {
                cluster = match self.next_cluster(cluster)? {
                    Some(n) => n,
                    None => return Ok(done),
                };
                pos -= cluster_bytes;
            }
            let in_cluster = pos / 512;
            let in_sector = (pos % 512) as usize;
            let chunk = core::cmp::min(wanted - done, 512 - in_sector);
            let lba = self.cluster_to_lba(cluster)? + in_cluster;
            self.dev.read_sector(lba as u64, &mut sector)?;
            out[done..done + chunk].copy_from_slice(&sector[in_sector..in_sector + chunk]);
            done += chunk;
            pos += chunk as u32;
        }
        Ok(done)
    }

    /// Escribe datos en un fichero, extendiendo su cadena de clusters y
    /// actualizando el slot de directorio. Devuelve los bytes escritos.
    pub fn write_file(
        &mut self,
        entry: &mut DirEntry,
        offset: u32,
        data: &[u8],
    ) -> Result<usize, FatError> {
        let cluster_bytes = (self.bpb.sectors_per_cluster as u32) * 512;
        if entry.first_cluster < 2 {
            entry.first_cluster = self.alloc_cluster()?;
        }
        let mut cluster = entry.first_cluster;
        let mut pos = offset;

        while pos >= cluster_bytes {
            let next = match self.next_cluster(cluster)? {
                Some(n) => n,
                None => {
                    let n = self.alloc_cluster()?;
                    self.set_fat_entry(cluster, n)?;
                    n
                }
            };
            cluster = next;
            pos -= cluster_bytes;
        }

        let mut done = 0usize;
        while done < data.len() {
            let in_cluster = pos / 512;
            let in_sector = (pos % 512) as usize;
            let chunk = core::cmp::min(data.len() - done, 512 - in_sector);
            let lba = self.cluster_to_lba(cluster)? + in_cluster;
            self.write_fs_bytes(
                (lba as u64) * 512 + in_sector as u64,
                &data[done..done + chunk],
            )?;
            done += chunk;
            pos += chunk as u32;

            if pos >= cluster_bytes && done < data.len() {
                let next = match self.next_cluster(cluster)? {
                    Some(n) => n,
                    None => {
                        let n = self.alloc_cluster()?;
                        self.set_fat_entry(cluster, n)?;
                        n
                    }
                };
                cluster = next;
                pos -= cluster_bytes;
            }
        }

        let end = offset.saturating_add(data.len() as u32);
        if end > entry.size {
            entry.size = end;
        }
        self.write_dir_entry(entry)?;
        Ok(done)
    }

    /// Construye los 32 bytes del slot de directorio de una entrada.
    fn slot_from_entry(&self, entry: &DirEntry) -> [u8; 32] {
        let mut slot = [0u8; 32];
        slot[0..11].copy_from_slice(&entry.name83);
        slot[11] = entry.attr;
        slot[14..16].copy_from_slice(&DOS_TIME.to_le_bytes());
        slot[16..18].copy_from_slice(&DOS_DATE.to_le_bytes());
        slot[20..22].copy_from_slice(&((entry.first_cluster >> 16) as u16).to_le_bytes());
        slot[22..24].copy_from_slice(&DOS_TIME.to_le_bytes());
        slot[24..26].copy_from_slice(&DOS_DATE.to_le_bytes());
        slot[26..28].copy_from_slice(&(entry.first_cluster as u16).to_le_bytes());
        slot[28..32].copy_from_slice(&entry.size.to_le_bytes());
        slot
    }

    /// Reescribe el slot de 32 bytes de una entrada ya existente.
    pub fn write_dir_entry(&mut self, entry: &DirEntry) -> Result<(), FatError> {
        let slot = self.slot_from_entry(entry);
        self.write_fs_bytes(
            (entry.slot_lba as u64) * 512 + entry.slot_offset as u64,
            &slot,
        )
    }

    /// Recorre los slots de un directorio. El callback devuelve `true` para
    /// detenerse; en ese caso el slot modificado se escribe de vuelta.
    fn scan_dir_slots<F>(&mut self, dir: Option<u32>, mut cb: F) -> Result<(), FatError>
    where
        F: FnMut(&mut [u8; 32], u32, usize) -> Result<bool, FatError>,
    {
        let dir = self.normalize_dir(dir);
        let mut sector = [0u8; 512];
        match dir {
            None => {
                for s in 0..self.bpb.root_dir_sectors {
                    let lba = self.lba_for_root_sector(s);
                    self.dev.read_sector(lba as u64, &mut sector)?;
                    for i in 0..16 {
                        let off = i * 32;
                        let mut slot = [0u8; 32];
                        slot.copy_from_slice(&sector[off..off + 32]);
                        if cb(&mut slot, lba, off)? {
                            self.write_fs_bytes((lba as u64) * 512 + off as u64, &slot)?;
                            return Ok(());
                        }
                    }
                }
            }
            Some(cluster) => {
                let mut current = cluster;
                let mut guard = 0u32;
                loop {
                    guard += 1;
                    if guard > self.bpb.cluster_count + 2 {
                        return Err(FatError::Corrupt("bucle recorriendo slots FAT"));
                    }
                    let base_lba = self.cluster_to_lba(current)?;
                    let mut eod = false;
                    for s in 0..self.bpb.sectors_per_cluster as u32 {
                        let lba = base_lba + s;
                        self.dev.read_sector(lba as u64, &mut sector)?;
                        for i in 0..16 {
                            let off = i * 32;
                            let mut slot = [0u8; 32];
                            slot.copy_from_slice(&sector[off..off + 32]);
                            if cb(&mut slot, lba, off)? {
                                self.write_fs_bytes((lba as u64) * 512 + off as u64, &slot)?;
                                return Ok(());
                            }
                            if slot[0] == 0x00 {
                                eod = true;
                            }
                        }
                    }
                    if eod {
                        return Ok(());
                    }
                    match self.next_cluster(current)? {
                        Some(n) => current = n,
                        None => break,
                    }
                }
            }
        }
        Ok(())
    }

    /// Localiza un slot libre (0x00 nunca usado o 0xE5 borrado).
    fn find_free_dir_slot(&mut self, dir: Option<u32>) -> Result<(u32, usize), FatError> {
        let dir = self.normalize_dir(dir);
        let mut found: Option<(u32, usize)> = None;
        self.scan_dir_slots(dir, |slot, lba, off| {
            if slot[0] == 0x00 || slot[0] == 0xE5 {
                found = Some((lba, off));
                Ok(true)
            } else {
                Ok(false)
            }
        })?;
        match found {
            Some(slot) => Ok(slot),
            None => match dir {
                Some(cluster) => self.append_cluster_to_dir(cluster),
                None => Err(FatError::Corrupt("directorio raiz lleno")),
            },
        }
    }

    /// Anade un cluster nuevo, a cero, al final de la cadena de un directorio.
    fn append_cluster_to_dir(&mut self, dir: u32) -> Result<(u32, usize), FatError> {
        let new_cluster = self.alloc_cluster()?;
        let zero = [0u8; 512];
        let base_lba = self.cluster_to_lba(new_cluster)?;
        for s in 0..self.bpb.sectors_per_cluster as u32 {
            self.dev.write_sector((base_lba + s) as u64, &zero)?;
        }
        let mut last = dir;
        let mut guard = 0u32;
        loop {
            guard += 1;
            if guard > self.bpb.cluster_count + 2 {
                return Err(FatError::Corrupt("bucle al extender directorio"));
            }
            match self.next_cluster(last)? {
                Some(n) => last = n,
                None => break,
            }
        }
        self.set_fat_entry(last, new_cluster)?;
        Ok((base_lba, 0))
    }

    fn create_entry_in(
        &mut self,
        parent: Option<u32>,
        name83: [u8; 11],
        attr: u8,
        first_cluster: u32,
        size: u32,
    ) -> Result<DirEntry, FatError> {
        let parent = self.normalize_dir(parent);
        let (lba, off) = self.find_free_dir_slot(parent)?;
        let entry = DirEntry {
            name83,
            attr,
            first_cluster,
            size,
            lfn: [0u16; LFN_MAX],
            lfn_len: 0,
            dir_cluster: parent,
            slot_lba: lba,
            slot_offset: off,
        };
        self.write_dir_entry(&entry)?;
        Ok(entry)
    }

    /// Crea (o trunca) un fichero. Si ya existe, se libera su cadena anterior.
    pub fn create_file(
        &mut self,
        parent: Option<u32>,
        name83: [u8; 11],
        attr: u8,
    ) -> Result<DirEntry, FatError> {
        let mut existing: Option<DirEntry> = None;
        self.for_each_dir_entry(parent, |e| {
            if e.name83 == name83 && !e.is_dir() {
                existing = Some(*e);
            }
        })?;
        if let Some(mut old) = existing {
            self.free_chain(old.first_cluster)?;
            old.first_cluster = 0;
            old.size = 0;
            old.attr = attr;
            self.write_dir_entry(&old)?;
            return Ok(old);
        }
        self.create_entry_in(parent, name83, attr, 0, 0)
    }

    /// Crea un directorio con las entradas `.` y `..`.
    pub fn create_dir(
        &mut self,
        parent: Option<u32>,
        name83: [u8; 11],
    ) -> Result<DirEntry, FatError> {
        let cluster = self.alloc_cluster()?;
        let base_lba = self.cluster_to_lba(cluster)?;
        let zero = [0u8; 512];
        self.dev.write_sector(base_lba as u64, &zero)?;

        let mut dot = [b' '; 11];
        dot[0] = b'.';
        let mut dotdot = [b' '; 11];
        dotdot[0] = b'.';
        dotdot[1] = b'.';
        let parent_cluster = match parent {
            Some(p) => p,
            None => 0,
        };
        for (i, (name, first)) in [(dot, cluster), (dotdot, parent_cluster)].iter().enumerate() {
            let mut slot = [0u8; 32];
            slot[0..11].copy_from_slice(name);
            slot[11] = ATTR_DIRECTORY;
            slot[14..16].copy_from_slice(&DOS_TIME.to_le_bytes());
            slot[16..18].copy_from_slice(&DOS_DATE.to_le_bytes());
            slot[20..22].copy_from_slice(&((*first >> 16) as u16).to_le_bytes());
            slot[22..24].copy_from_slice(&DOS_TIME.to_le_bytes());
            slot[24..26].copy_from_slice(&DOS_DATE.to_le_bytes());
            slot[26..28].copy_from_slice(&(*first as u16).to_le_bytes());
            self.write_fs_bytes((base_lba as u64) * 512 + (i * 32) as u64, &slot)?;
        }

        self.create_entry_in(parent, name83, ATTR_DIRECTORY, cluster, 0)
    }

    /// Borra una entrada marcando el slot con 0xE5 y liberando su cadena.
    pub fn delete_entry(&mut self, entry: &DirEntry) -> Result<(), FatError> {
        self.free_chain(entry.first_cluster)?;
        let mut slot = [0u8; 32];
        let off = (entry.slot_lba as u64) * 512 + entry.slot_offset as u64;
        self.read_fs_bytes(off, &mut slot)?;
        slot[0] = 0xE5;
        self.write_fs_bytes(off, &slot)
    }

    /// Cambia los atributos de una entrada.
    pub fn set_entry_attrs(
        &mut self,
        entry: &mut DirEntry,
        attr: u8,
    ) -> Result<(), FatError> {
        entry.attr = attr;
        self.write_dir_entry(entry)
    }

    /// Renombra una entrada 8.3 (no reescribe posibles nombres largos VFAT).
    pub fn rename_entry(
        &mut self,
        entry: &mut DirEntry,
        name83: [u8; 11],
    ) -> Result<(), FatError> {
        entry.name83 = name83;
        self.write_dir_entry(entry)
    }

    /// Numero de clusters libres (para INT 21h/36h).
    ///
    /// Se lee la FAT sector a sector en lugar de usar `raw_fat_entry` por
    /// cluster: en un volumen de 129022 clusters eso serian 129022 lecturas
    /// ATA PIO; con este buffered basta con recorrer ~1009 sectores de FAT.
    pub fn count_free_clusters(&mut self) -> Result<u32, FatError> {
        let max = self.bpb.cluster_count + 2;
        if max <= 2 {
            return Ok(0);
        }
        let entry_bytes: usize = match self.kind {
            FatType::Fat12 | FatType::Fat16 => 2,
            FatType::Fat32 => 4,
        };
        let base = self.fat_byte_offset();
        let mut sector = [0u8; 512];
        let mut next_sector = [0u8; 512];
        let mut cached_lba = None;
        let mut free = 0u32;

        for cluster in 2..max {
            let byte_off = match self.kind {
                FatType::Fat12 => cluster as u64 + (cluster as u64) / 2,
                FatType::Fat16 => (cluster as u64) * 2,
                FatType::Fat32 => (cluster as u64) * 4,
            };
            let abs = base + byte_off;
            let lba = abs / 512;
            let in_sector = (abs % 512) as usize;
            if cached_lba != Some(lba) {
                self.dev.read_sector(lba, &mut sector)?;
                if in_sector + entry_bytes > 512 {
                    self.dev.read_sector(lba + 1, &mut next_sector)?;
                }
                cached_lba = Some(lba);
            }

            let mut raw = [0u8; 4];
            if in_sector + entry_bytes <= 512 {
                raw[..entry_bytes].copy_from_slice(&sector[in_sector..in_sector + entry_bytes]);
            } else {
                let first = 512 - in_sector;
                raw[..first].copy_from_slice(&sector[in_sector..512]);
                raw[first..entry_bytes]
                    .copy_from_slice(&next_sector[..entry_bytes - first]);
            }

            let value = match self.kind {
                FatType::Fat12 => {
                    let word = u16::from_le_bytes([raw[0], raw[1]]) as u32;
                    if cluster & 1 == 0 { word & 0x0FFF } else { word >> 4 }
                }
                FatType::Fat16 => u16::from_le_bytes([raw[0], raw[1]]) as u32,
                FatType::Fat32 => u32::from_le_bytes(raw) & 0x0FFF_FFFF,
            };
            if value == 0 {
                free += 1;
            }
        }
        Ok(free)
    }

    /// Devuelve el cluster padre de un directorio (`None` = raiz).
    pub fn parent_of(&mut self, dir: u32) -> Result<Option<u32>, FatError> {
        let mut parent = None;
        self.for_each_dir_entry(Some(dir), |e| {
            if e.name83[0] == b'.' && e.name83[1] == b'.' && e.is_dir() {
                parent = if e.first_cluster == 0 {
                    None
                } else {
                    Some(e.first_cluster)
                };
            }
        })?;
        Ok(parent)
    }
}
