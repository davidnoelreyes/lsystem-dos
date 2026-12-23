; DISKTEST.COM - prueba INT 13h (BIOS de disco) del emulador: reset, geometria y
; lectura del sector 0 (boot) verificando la firma 55 AA (nasm, 8086)
        cpu 8086
        BITS 16
        ORG 0x100
start:
        ; reset de disco
        xor     ax, ax
        mov     dl, 0x80
        int     0x13
        jc      fail
        ; geometria
        mov     ah, 0x08
        mov     dl, 0x80
        int     0x13
        jc      fail
        ; CL = sectores/pista, DH+1 = cabezas, CH = cilindros bajos
        mov     al, cl
        and     al, 0x3F
        call    hex
        mov     al, ' '
        call    putc
        mov     al, dh
        inc     al
        call    hex
        mov     al, ' '
        call    putc
        mov     al, ch
        call    hex
        mov     al, ' '
        call    putc
        ; leer sector 0 -> ES:BX (ES=0 en COM)
        mov     ax, 0x0201
        mov     cx, 0x0001      ; cilindro 0, sector 1
        mov     dx, 0x0080      ; cabeza 0, unidad 0x80
        mov     bx, buf
        int     0x13
        jc      fail
        ; firma 55 AA al final del sector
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
hex:    ; AL -> 2 digitos
        push    ax
        mov     cl, 4
        shr     al, cl
        call    .d
        pop     ax
        and     al, 0x0F
.d:
        add     al, '0'
        cmp     al, '9'
        jbe     .p
        add     al, 7
.p:     call    putc
        ret
fmsg:   db      'FALLO$'
buf:    times 512 db 0
