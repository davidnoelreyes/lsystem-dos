; DISK25.COM - prueba INT 25h (lectura absoluta del sector 0) e INT 1Ah (ticks)
        cpu 8086
        BITS 16
        ORG 0x100
start:
        ; INT 25h: leer sector 0 en buf
        mov     bx, buf
        mov     cx, 1
        mov     dx, 0
        mov     al, 2          ; unidad C:
        int     0x25
        add     sp, 2          ; descartar los flags que deja DOS
        jc      fail
        ; firma 55 AA al final del sector
        mov     al, [buf + 510]
        call    hex
        mov     al, [buf + 511]
        call    hex
        mov     al, ' '
        call    putc
        ; INT 1Ah: leer ticks dos veces hasta que cambien
        mov     ah, 0
        int     0x1A
        mov     [t0], dx
wait_tick:
        mov     ah, 0
        int     0x1A
        cmp     dx, word [t0]
        je      wait_tick
        mov     al, 'T'
        call    putc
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
hex:    push    ax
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
t0:     dw      0
buf:    times 512 db 0
