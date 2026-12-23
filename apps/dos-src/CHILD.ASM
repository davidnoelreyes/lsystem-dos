; CHILD.COM - programa hijo lanzado por PARENT.COM via EXEC
        cpu 8086
        BITS 16
        ORG 0x100
start:
        mov     dx, msg
        mov     ah, 0x09
        int     0x21
        mov     ax, 0x4C00
        int     0x21
msg:    db      'HIJO: ejecutado por EXEC!', 13, 10, '$'
