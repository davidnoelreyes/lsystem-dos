#!/usr/bin/env python3
# Genera una imagen NTFS minima para probar el lector NTFS de rust-dos-kernel.
# No es una imagen NTFS completa para Windows; es suficiente para el parser.
import struct, sys, os

out = sys.argv[1] if len(sys.argv) > 1 else 'build/ntfs.img'
os.makedirs(os.path.dirname(out), exist_ok=True)

sector = 512
cluster = 4096  # 8 sectors
spc = cluster // sector
total_sectors = 4096  # 2MB
img = bytearray(total_sectors * sector)

# Boot sector
b = img
b[0:3] = bytes([0xEB,0x52,0x90])
b[3:11] = b'NTFS    '
struct.pack_into('<H', b, 11, sector)
b[13] = spc
struct.pack_into('<H', b, 14, 0) # reserved
b[16] = 0 # num fats
struct.pack_into('<H', b, 17, 0)
struct.pack_into('<H', b, 19, 0)
b[21] = 0xF8
struct.pack_into('<H', b, 22, 0)
struct.pack_into('<H', b, 24, 0)
struct.pack_into('<H', b, 26, 0)
struct.pack_into('<I', b, 28, 0)
struct.pack_into('<I', b, 32, 0)
struct.pack_into('<Q', b, 40, total_sectors - 1)
mft_cluster = 4
struct.pack_into('<Q', b, 48, mft_cluster)
struct.pack_into('<Q', b, 56, 5) # mftmirr
# clusters per MFT record: -10 => 2^10 = 1024 bytes
b[64] = (-10) & 0xFF
b[68] = (-10) & 0xFF
struct.pack_into('<Q', b, 72, 0x12345678)
b[510] = 0x55; b[511] = 0xAA

def write_mft_record(rec_no, flags, name, parent, is_dir, data=b''):
    rec = bytearray(1024)
    rec[0:4] = b'FILE'
    struct.pack_into('<H', rec, 4, 48)   # usa offset
    struct.pack_into('<H', rec, 6, 3)    # usa count (1 sig + 2 fixups for 1024 bytes)
    struct.pack_into('<Q', rec, 8, 0)    # lsn
    struct.pack_into('<H', rec, 16, rec_no)
    struct.pack_into('<H', rec, 18, 1)   # link count
    struct.pack_into('<H', rec, 20, 56)  # attrs offset
    struct.pack_into('<H', rec, 22, (2 if is_dir else 0) | 1) # flags
    struct.pack_into('<I', rec, 24, 1024) # bytes in use
    struct.pack_into('<I', rec, 28, 1024) # allocated
    # fixup signature
    struct.pack_into('<H', rec, 48, 0x0001)

    off = 56
    # $STANDARD_INFORMATION 0x10 resident
    std = bytes(48)
    attr_len = (24 + len(std) + 7) & ~7
    rec[off:off+4] = struct.pack('<I', 0x10)
    rec[off+4:off+8] = struct.pack('<I', attr_len)
    rec[off+8] = 0 # resident
    rec[off+9] = 0
    rec[off+16:off+20] = struct.pack('<I', len(std))
    rec[off+20:off+22] = struct.pack('<H', 24)
    rec[off+24:off+24+len(std)] = std
    off += attr_len

    # $FILE_NAME 0x30 resident
    name_bytes = name.encode('utf-16-le')
    fn_val = bytearray(66 + len(name_bytes))
    struct.pack_into('<Q', fn_val, 0, parent & 0x0000FFFFFFFFFFFF)
    struct.pack_into('<Q', fn_val, 8, 0)
    struct.pack_into('<Q', fn_val, 16, 0)
    struct.pack_into('<Q', fn_val, 24, 0)
    struct.pack_into('<Q', fn_val, 32, 0)
    struct.pack_into('<Q', fn_val, 40, len(data))
    struct.pack_into('<I', fn_val, 48, 0x20)
    fn_val[64] = len(name)
    fn_val[65] = 1 # win32
    fn_val[66:] = name_bytes
    attr_len = (24 + len(fn_val) + 7) & ~7
    rec[off:off+4] = struct.pack('<I', 0x30)
    rec[off+4:off+8] = struct.pack('<I', attr_len)
    rec[off+8] = 0
    rec[off+9] = 0
    rec[off+16:off+20] = struct.pack('<I', len(fn_val))
    rec[off+20:off+22] = struct.pack('<H', 24)
    rec[off+24:off+24+len(fn_val)] = fn_val
    off += attr_len

    # $DATA 0x80 resident if small
    if data is not None and len(data) > 0 and not is_dir:
        attr_len = (24 + len(data) + 7) & ~7
        rec[off:off+4] = struct.pack('<I', 0x80)
        rec[off+4:off+8] = struct.pack('<I', attr_len)
        rec[off+8] = 0
        rec[off+16:off+20] = struct.pack('<I', len(data))
        rec[off+20:off+22] = struct.pack('<H', 24)
        rec[off+24:off+24+len(data)] = data
        off += attr_len

    # end marker
    rec[off:off+4] = struct.pack('<I', 0xFFFFFFFF)
    rec[off+4:off+8] = struct.pack('<I', 0)

    # fixup: copy original bytes at sector ends
    for i in range(1,3):
        pos = i*512 - 2
        struct.pack_into('<H', rec, 50 + i*2 - 2, struct.unpack_from('<H', rec, pos)[0])
        struct.pack_into('<H', rec, pos, 0x0001)

    # write
    base = mft_cluster * cluster + rec_no * 1024
    img[base:base+1024] = rec

# $MFT record 0
mft = bytearray(1024)
mft[0:4]=b'FILE'
struct.pack_into('<H', mft, 4, 48)
struct.pack_into('<H', mft, 6, 3)
struct.pack_into('<H', mft, 16, 0)
struct.pack_into('<H', mft, 18, 1)
struct.pack_into('<H', mft, 20, 56)
struct.pack_into('<H', mft, 22, 1)
struct.pack_into('<I', mft, 24, 1024)
struct.pack_into('<I', mft, 28, 1024)
struct.pack_into('<H', mft, 48, 0x0001)
off=56
# $STANDARD_INFORMATION
std=bytes(48); attr_len=(24+len(std)+7)&~7
mft[off:off+4]=struct.pack('<I',0x10); mft[off+4:off+8]=struct.pack('<I',attr_len); mft[off+16:off+20]=struct.pack('<I',len(std)); mft[off+20:off+22]=struct.pack('<H',24); mft[off+24:off+24+len(std)]=std; off+=attr_len
# $FILE_NAME
name='$MFT'.encode('utf-16-le'); fnv=bytearray(66+len(name)); struct.pack_into('<Q',fnv,0,5); fnv[64]=4; fnv[65]=1; fnv[66:]=name
attr_len=(24+len(fnv)+7)&~7
mft[off:off+4]=struct.pack('<I',0x30); mft[off+4:off+8]=struct.pack('<I',attr_len); mft[off+16:off+20]=struct.pack('<I',len(fnv)); mft[off+20:off+22]=struct.pack('<H',24); mft[off+24:off+24+len(fnv)]=fnv; off+=attr_len
# $DATA non-resident pointing to MFT itself (16 clusters = 64KB worth)
run = bytes([0x11, 16, mft_cluster & 0xFF]) # length 16 clusters, offset mft_cluster (1-byte signed)
data_size = 16 * cluster
attr_len = (64 + len(run) + 7) & ~7
mft[off:off+4]=struct.pack('<I',0x80); mft[off+4:off+8]=struct.pack('<I',attr_len); mft[off+8]=1
struct.pack_into('<Q',mft,off+16,0) # start vcn
struct.pack_into('<Q',mft,off+24,15) # last vcn
struct.pack_into('<H',mft,off+32,64) # run offset
struct.pack_into('<Q',mft,off+40,0) # alloc
struct.pack_into('<Q',mft,off+48,data_size) # real
struct.pack_into('<Q',mft,off+56,data_size) # init
mft[off+64:off+64+len(run)] = run
off+=attr_len
mft[off:off+4]=struct.pack('<I',0xFFFFFFFF); mft[off+4:off+8]=struct.pack('<I',0)
for i in range(1,3):
    pos=i*512-2
    struct.pack_into('<H',mft,50+i*2-2, struct.unpack_from('<H',mft,pos)[0])
    struct.pack_into('<H',mft,pos,0x0001)
img[mft_cluster*cluster:mft_cluster*cluster+1024]=mft

# root dir record 5
write_mft_record(5, 3, '.', 5, True, b'')
# a file
write_mft_record(16, 1, 'HOLA.TXT', 5, False, b'Hola NTFS desde rust-dos-kernel\r\n')
write_mft_record(17, 1, 'LEEME.TXT', 5, False, b'NTFS read-only (ntfsprogs-inspired)\r\n')

open(out,'wb').write(img)
print(out)
