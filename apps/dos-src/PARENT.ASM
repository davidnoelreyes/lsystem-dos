; PARENT.COM - lanza CHILD.COM con INT 21h AH=4Bh (EXEC) y continua
        cpu 8086
        BITS 16
        ORG 0x100
start:
        mov     dx, prog
        mov     bx, paramblk
        mov     ax, 0x4B00
        int     0x21
        jc      fail
        ; leer codigo de salida del hijo (AH=4Dh)
        mov     ah, 0x4D
        int     0x21
        mov     dl, al
        add     dl, '0'
        mov     ah, 0x02
        int     0x21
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
prog:   db      'CHILD.COM', 0
paramblk:
        dw      0              ; entorno
        dw      tail           ; cola de comando (offset)
        dw      0              ; ... (segmento)
        dd      0              ; FCB1
        dd      0              ; FCB2
tail:   db      0, 13
msg_ok: db      'PADRE: hijo termino OK', 13, 10, '$'
msg_fail: db    'PADRE: fallo EXEC', 13, 10, '$'
