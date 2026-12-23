; ANSTEST.COM - emite secuencias ANSI (limpiar pantalla, home) y texto
        cpu 8086
        BITS 16
        ORG 0x100
start:
        mov     dx, seq1
        mov     ah, 0x09
        int     0x21
        mov     dx, msg
        mov     ah, 0x09
        int     0x21
        mov     ax, 0x4C00
        int     0x21
seq1:   db      27, '[2J', 27, '[H', '$'
msg:    db      'ANSI OK', 13, 10, '$'
