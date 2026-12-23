; PARENT2.COM - lanza CHILD2.EXE con INT 21h AH=4Bh (EXEC) y continua
        cpu 8086
        BITS 16
        ORG 0x100
start:
        mov     dx, prog
        mov     bx, paramblk
        mov     ax, 0x4B00
        int     0x21
        jc      fail
        mov     dx, msg_ok
        mov     ah, 0x09
        int     0x21
        mov     ax, 0x4C00
        int     0x21
fail:
        mov     dx, msg_fail
        mov     ah, 0x09
        int     0x21
        mov     ax, 0x4C01
        int     0x21
prog:   db      'CHILD2.EXE', 0
paramblk:
        dw      0
        dw      tail
        dw      0
        dd      0
        dd      0
tail:   db      0, 13
msg_ok: db      'PADRE2: hijo EXE termino OK', 13, 10, '$'
msg_fail: db    'PADRE2: fallo EXEC', 13, 10, '$'
