; EDDTEST.COM - prueba INT 13h extendido: 41h (extensiones), 48h (geometria),
; 42h (lectura LBA con DAP) del sector 0 y firma 55AA (nasm, 8086)
        cpu 8086
        BITS 16
        ORG 0x100
start:
        ; AH=41h: extensiones presentes (BX=55AA -> AA55)
        mov     bx, 0x55AA
        mov     dl, 0x80
        mov     ah, 0x41
        int     0x13
        jc      fail
        ; AH=48h: geometria mejorada
        mov     si, geom
        mov     ah, 0x48
        mov     dl, 0x80
        int     0x13
        jc      fail
        mov     al, [geom + 8] ; sectores/pista
        call    hex
        mov     al, ' '
        call    putc
        ; AH=42h: leer sector 0 por LBA
        mov     si, dap
        mov     ah, 0x42
        mov     dl, 0x80
        int     0x13
        jc      fail
        mov     al, [buf + 510]
        call    hex
        mov     al, [buf + 511]
        call    hex
        mov     ax, 0x4C00
        int     0x21
fail:
        mov     dx, fmsg
        mov     ah, 0x09
        int     0x21
        mov     ax, 0x4C01
        int     0x21
putc:
        mov     ah, 0x0E
        mov     bx, 0x0007
        int     0x10
        ret
hex:
        push    ax
        mov     cl, 4
        shr     al, cl
        call    .d
        pop     ax
        and     al, 0x0F
.d:     add     al, '0'
        cmp     al, '9'
        jbe     .p
        add     al, 7
.p:     call    putc
        ret
fmsg:   db      'FALLO$'
dap:    db      16, 0
        dw      1
        dw      buf
        dw      0
        dq      0
geom:   times 26 db 0
buf:    times 512 db 0
