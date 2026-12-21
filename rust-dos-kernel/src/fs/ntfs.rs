//! Lector NTFS minimo (solo lectura), inspirado en las estructuras de
//! ntfsprogs/libntfs (yura-pakhuchiy/ntfsprogs, GPL-2.0).
//!
//! Soporta: boot sector NTFS, lectura de $MFT, atributos residentes/no residentes
//! (data runs), $FILE_NAME y listado basico del directorio raiz (INDX).

use crate::fs::BlockDevice;

pub const FILE_MFT: u64 = 0;
pub const FILE_ROOT: u64 = 5;

#[derive(Clone, Copy, Debug)]
pub enum NtfsError {
    Io(&'static str),
    BadSignature,
    BadBoot,
    BadMft,
    NotFound,
    Unsupported,
}

impl From<&'static str> for NtfsError {
    fn from(e: &'static str) -> Self { NtfsError::Io(e) }
}

#[derive(Clone, Copy)]
pub struct NtfsBoot {
    pub bytes_per_sector: u16,
    pub sectors_per_cluster: u8,
    pub mft_cluster: u64,
    pub mft_record_size: usize,
    pub index_record_size: usize,
    pub total_sectors: u64,
}

pub struct Ntfs<D: BlockDevice> {
    dev: D,
    boot: NtfsBoot,
}

impl<D: BlockDevice> Ntfs<D> {
    pub fn boot(&self) -> NtfsBoot { self.boot }

    pub fn mount(mut dev: D) -> Result<Self, NtfsError> {
        let mut sec = [0u8; 512];
        dev.read_sector(0, &mut sec).map_err(|_| NtfsError::Io("lectura boot NTFS"))?;
        if &sec[3..11] != b"NTFS    " { return Err(NtfsError::BadSignature); }
        let bytes_per_sector = u16::from_le_bytes([sec[11], sec[12]]);
        let sectors_per_cluster = sec[13];
        let total_sectors = u64::from_le_bytes(sec[40..48].try_into().unwrap());
        let mft_cluster = u64::from_le_bytes(sec[48..56].try_into().unwrap());
        let mft_raw = sec[64] as i8;
        let idx_raw = sec[68] as i8;
        if bytes_per_sector < 512 || sectors_per_cluster == 0 { return Err(NtfsError::BadBoot); }
        let mft_record_size = if mft_raw < 0 { 1usize << (-mft_raw as u32) } else { (mft_raw as usize) * (sectors_per_cluster as usize) * (bytes_per_sector as usize) };
        let index_record_size = if idx_raw < 0 { 1usize << (-idx_raw as u32) } else { (idx_raw as usize) * (sectors_per_cluster as usize) * (bytes_per_sector as usize) };
        if mft_record_size < 256 || mft_record_size > 4096 { return Err(NtfsError::BadBoot); }
        Ok(Self { dev, boot: NtfsBoot { bytes_per_sector, sectors_per_cluster, mft_cluster, mft_record_size, index_record_size, total_sectors } })
    }

    fn read_bytes(&mut self, offset: u64, out: &mut [u8]) -> Result<(), NtfsError> {
        let mut done = 0usize;
        let mut sec = [0u8; 512];
        while done < out.len() {
            let off = offset + done as u64;
            let lba = off / 512;
            let in_sec = (off % 512) as usize;
            let n = core::cmp::min(out.len()-done, 512-in_sec);
            self.dev.read_sector(lba, &mut sec).map_err(|_| NtfsError::Io("lectura NTFS"))?;
            out[done..done+n].copy_from_slice(&sec[in_sec..in_sec+n]);
            done += n;
        }
        Ok(())
    }

    fn cluster_to_bytes(&self, cluster: u64) -> u64 {
        cluster * (self.boot.sectors_per_cluster as u64) * (self.boot.bytes_per_sector as u64)
    }

    pub fn read_mft_record(&mut self, record_no: u64, out: &mut [u8]) -> Result<(), NtfsError> {
        let mft_off = self.cluster_to_bytes(self.boot.mft_cluster);
        let rec_off = mft_off + record_no * (self.boot.mft_record_size as u64);
        let n = core::cmp::min(out.len(), self.boot.mft_record_size);
        self.read_bytes(rec_off, &mut out[..n])?;
        if &out[0..4] != b"FILE" { return Err(NtfsError::BadMft); }
        self.apply_fixup(out, n)?;
        Ok(())
    }

    fn apply_fixup(&self, rec: &mut [u8], len: usize) -> Result<(), NtfsError> {
        if len < 8 { return Err(NtfsError::BadMft); }
        let usa_off = u16::from_le_bytes([rec[4], rec[5]]) as usize;
        let usa_count = u16::from_le_bytes([rec[6], rec[7]]) as usize;
        if usa_count < 2 || usa_off + usa_count*2 > len { return Err(NtfsError::BadMft); }
        let sig = u16::from_le_bytes([rec[usa_off], rec[usa_off+1]]);
        for i in 1..usa_count {
            let off = i * 512 - 2;
            if off + 2 > len { break; }
            let actual = u16::from_le_bytes([rec[off], rec[off+1]]);
            if actual != sig { return Err(NtfsError::BadMft); }
            let repl = u16::from_le_bytes([rec[usa_off + i*2], rec[usa_off + i*2 + 1]]);
            rec[off] = repl as u8; rec[off+1] = (repl >> 8) as u8;
        }
        Ok(())
    }

    pub fn read_attr_unnamed(&mut self, record: &[u8], type_id: u32, out: &mut [u8]) -> Result<usize, NtfsError> {
        let attr_off = u16::from_le_bytes([record[20], record[21]]) as usize;
        let mut off = attr_off;
        while off + 16 <= record.len() {
            let atype = u32::from_le_bytes(record[off..off+4].try_into().unwrap());
            if atype == 0xFFFF_FFFF { break; }
            let len = u32::from_le_bytes(record[off+4..off+8].try_into().unwrap()) as usize;
            if len == 0 || off+len > record.len() { break; }
            let non_res = record[off+8];
            let name_len = record[off+9] as usize;
            if atype == type_id && name_len == 0 {
                if non_res == 0 {
                    let val_len = u32::from_le_bytes(record[off+16..off+20].try_into().unwrap()) as usize;
                    let val_off = u16::from_le_bytes(record[off+20..off+22].try_into().unwrap()) as usize;
                    let n = core::cmp::min(val_len, out.len());
                    out[..n].copy_from_slice(&record[off+val_off..off+val_off+n]);
                    return Ok(n);
                } else {
                    return self.read_nonresident(record, off, out);
                }
            }
            off += len;
        }
        Err(NtfsError::NotFound)
    }

    fn read_nonresident(&mut self, record: &[u8], attr: usize, out: &mut [u8]) -> Result<usize, NtfsError> {
        let real_size = u64::from_le_bytes(record[attr+48..attr+56].try_into().unwrap()) as usize;
        let run_off = u16::from_le_bytes(record[attr+32..attr+34].try_into().unwrap()) as usize;
        let mut pos = run_off;
        let mut lcn: i64 = 0;
        let mut written = 0usize;
        let max = core::cmp::min(real_size, out.len());
        while pos < record.len() {
            let header = record[pos]; pos += 1;
            if header == 0 { break; }
            let len_len = (header & 0x0F) as usize;
            let off_len = ((header >> 4) & 0x0F) as usize;
            if pos + len_len + off_len > record.len() { break; }
            let mut run_len: u64 = 0;
            for i in 0..len_len { run_len |= (record[pos+i] as u64) << (8*i); }
            pos += len_len;
            let mut delta: i64 = 0;
            if off_len > 0 {
                for i in 0..off_len { delta |= (record[pos+i] as i64) << (8*i); }
                // sign extend
                let sign_bit = 1i64 << (off_len*8 - 1);
                if delta & sign_bit != 0 { delta -= 1i64 << (off_len*8); }
                pos += off_len;
            }
            lcn += delta;
            let bytes = (run_len as usize) * (self.boot.sectors_per_cluster as usize) * (self.boot.bytes_per_sector as usize);
            let to_read = core::cmp::min(bytes, max.saturating_sub(written));
            if to_read > 0 {
                self.read_bytes(self.cluster_to_bytes(lcn as u64), &mut out[written..written+to_read])?;
                written += to_read;
                if written >= max { break; }
            }
        }
        Ok(written)
    }

    /// Lee nombre de archivo desde atributo FILE_NAME (0x30) de un record.
    pub fn file_name(&mut self, record: &[u8], out: &mut [u8; 64]) -> Result<(usize, u64, bool), NtfsError> {
        let attr_off = u16::from_le_bytes([record[20], record[21]]) as usize;
        let mut off = attr_off;
        while off + 16 <= record.len() {
            let atype = u32::from_le_bytes(record[off..off+4].try_into().unwrap());
            if atype == 0xFFFF_FFFF { break; }
            let len = u32::from_le_bytes(record[off+4..off+8].try_into().unwrap()) as usize;
            if len == 0 || off+len > record.len() { break; }
            let non_res = record[off+8];
            if atype == 0x30 && non_res == 0 {
                let val_off = u16::from_le_bytes(record[off+20..off+22].try_into().unwrap()) as usize;
                let v = off + val_off;
                if v + 66 > record.len() { off += len; continue; }
                let parent = u64::from_le_bytes(record[v..v+8].try_into().unwrap()) & 0x0000_FFFF_FFFF_FFFF;
                let name_len = record[v+64] as usize;
                let namespace = record[v+65];
                let is_dir = (u32::from_le_bytes(record[22..26].try_into().unwrap()) & 0x02) != 0;
                if namespace == 2 && name_len > 0 { off += len; continue; }
                let mut n=0usize;
                for i in 0..name_len {
                    let p = v + 66 + i*2;
                    if p+2 > record.len() { break; }
                    let ch = u16::from_le_bytes([record[p], record[p+1]]);
                    out[n] = if ch < 128 { ch as u8 } else { b'?' };
                    n+=1; if n>=64 { break; }
                }
                return Ok((n, parent, is_dir));
            }
            off += len;
        }
        Err(NtfsError::NotFound)
    }

    /// Lista entradas del directorio raiz (parent = 5) escaneando MFT.
    pub fn for_each_root_entry<F: FnMut(&[u8], bool, u64)>(&mut self, mut cb: F) -> Result<usize, NtfsError> {
        let mut mft = [0u8; 1024];
        let mut name = [0u8; 64];
        self.read_mft_record(0, &mut mft)?;
        let mut data_size: u64 = 0;
        let attr_off = u16::from_le_bytes([mft[20], mft[21]]) as usize;
        let mut off = attr_off;
        while off + 16 <= mft.len() {
            let atype = u32::from_le_bytes(mft[off..off+4].try_into().unwrap());
            if atype == 0xFFFF_FFFF { break; }
            let len = u32::from_le_bytes(mft[off+4..off+8].try_into().unwrap()) as usize;
            if len == 0 || off+len > mft.len() { break; }
            if atype == 0x80 && mft[off+8] == 1 {
                data_size = u64::from_le_bytes(mft[off+48..off+56].try_into().unwrap());
                break;
            }
            off += len;
        }
        let count_records = if data_size == 0 { 64 } else { core::cmp::min(data_size / (self.boot.mft_record_size as u64), 256) };
        let mut found = 0usize;
        let mut rec = [0u8; 1024];
        for i in 16..count_records {
            if self.read_mft_record(i, &mut rec).is_err() { continue; }
            let flags = u16::from_le_bytes([rec[22], rec[23]]);
            if flags & 0x01 == 0 { continue; }
            let is_dir = flags & 0x02 != 0;
            if let Ok((nlen, parent, _)) = self.file_name(&rec, &mut name) {
                if parent == FILE_ROOT && nlen > 0 {
                    cb(&name[..nlen], is_dir, i);
                    found += 1;
                }
            }
        }
        Ok(found)
    }
}
