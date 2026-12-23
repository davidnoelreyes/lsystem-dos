; SYSTEST.COM - prueba 5Dh/06 (SDA), 63h (DBCS), 65h, 66h (code page), 8Fh, 18h
        cpu 8086
        BITS 16
        ORG 0x100
start:
        ; 5Dh AL=06 -> DS:SI = SDA (esperado DS=0060)
        mov     ax, 0x5D06
        int     0x21
        mov     ax, ds
        call    hexw
        mov     al, ' '
        call    putc
        ; 63h -> DS:SI tabla DBCS (primer byte 0 en SBCS)
        mov     ax, 0x6300
        int     0x21
        mov     al, [si]
        add     al, '0'
        call    putc
        mov     al, ' '
        call    putc
        ; 66h AL=1 -> BX=DX=437 (0x01B5)
        mov     ax, 0x6601
        int     0x21
        mov     ax, bx
        call    hexw
        mov     al, ' '
        call    putc
        ; 65h -> buffer (code page 437 en offset 4)
        mov     ax, 0x6501
        mov     dx, cinfo
        int     0x21
        mov     al, [cinfo + 4]
        call    hex
        mov     al, ' '
        call    putc
        ; 8Fh -> pais 1
        mov     ax, 0x8F00
        mov     dx, cinfo
        int     0x21
        mov     ax, bx
        call    hexw
        mov     al, ' '
        call    putc
        ; 18h -> AL=0
        mov     ah, 0x18
        int     0x21
        add     al, '0'
        call    putc
        mov     ax, 0x4C00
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
        call    .dig
        pop     ax
        and     al, 0x0F
.dig:
        add     al, '0'
        cmp     al, '9'
        jbe     .p
        add     al, 7
.p:     call    putc
        ret
hexw:   ; AX -> 4 digitos
        push    ax
        mov     al, ah
        call    hex
        pop     ax
        call    hex
        ret
cinfo:  times 64 db 0
