#!/usr/bin/env python3
"""Empaqueta un binario 16-bit plano en un MZ .EXE real (header DOS estandar).

Uso: make_exe.py entrada.bin salida.exe [ss] [sp] [cs] [ip]
Cabecera de 32 bytes (2 parrafos), sin reubicaciones, un solo segmento.
"""
import struct
import sys

def main() -> int:
    if len(sys.argv) < 3:
        print(__doc__)
        return 2
    src, dst = sys.argv[1], sys.argv[2]
    ss = int(sys.argv[3], 0) if len(sys.argv) > 3 else 0
    sp = int(sys.argv[4], 0) if len(sys.argv) > 4 else 0xFFFE
    cs = int(sys.argv[5], 0) if len(sys.argv) > 5 else 0
    ip = int(sys.argv[6], 0) if len(sys.argv) > 6 else 0

    code = open(src, "rb").read()
    hdr_paras = 2                       # 32 bytes de cabecera
    hdr_len = hdr_paras * 16
    total = hdr_len + len(code)
    pages = (total + 511) // 512
    last = total % 512                  # 0 => 512 (e_cblp=0 significa pagina completa)

    hdr = struct.pack(
        "<14H",
        0x5A4D,      # e_magic 'MZ'
        last,        # e_cblp
        pages,       # e_cp
        0,           # e_crlc (sin reubicaciones)
        hdr_paras,   # e_cparhdr
        0x10,        # e_minalloc
        0xFFFF,      # e_maxalloc
        ss,          # e_ss
        sp,          # e_sp
        0,           # e_csum
        ip,          # e_ip
        cs,          # e_cs
        0x1C,        # e_lfarlc
        0,           # e_ovno
    )
    with open(dst, "wb") as f:
        f.write(hdr)
        f.write(b"\x00" * (hdr_len - len(hdr)))
        f.write(code)
    print(f"OK {dst} ({total} bytes, {pages} paginas, entry {cs:04X}:{ip:04X})")
    return 0

if __name__ == "__main__":
    raise SystemExit(main())
