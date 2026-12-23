; MOUSETEST.COM - INT 33h sobre el raton PS/2 real: reset, set position, get position
        cpu 8086
        BITS 16
        ORG 0x100
start:
        mov     ax, 0           ; reset: AX=FFFF si hay raton, BX=botones
        int     0x33
        call    hexw
        mov     al, ' '
        call    putc
        ; fijar posicion a (0x0100, 0x00C8)
        mov     ax, 4
        mov     cx, 0x0100
        mov     dx, 0x00C8
        int     0x33
        ; leer posicion
        mov     ax, 3
        int     0x33
        mov     ax, cx
        call    hexw
        mov     al, ' '
        call    putc
        mov     ax, dx
        call    hexw
        mov     ax, 0x4C00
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
hexw:   push    ax
        mov     al, ah
        call    hex
        pop     ax
        call    hex
        ret
