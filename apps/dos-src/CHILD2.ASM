; CHILD2.ASM - hijo MZ .EXE lanzado por EXEC (nasm, sin ORG)
        cpu 8086
        BITS 16
start:
        mov     ax, cs
        mov     ds, ax
        mov     dx, msg
        mov     ah, 0x09
        int     0x21
        mov     ax, 0x4C00
        int     0x21
msg:    db      'HIJO EXE: ejecutado por EXEC!', 13, 10, '$'
