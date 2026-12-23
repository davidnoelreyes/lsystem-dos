; API.COM - ejercita funciones INT 21h portadas del kernel FreeDOS (nasm)
        cpu 8086
        BITS 16
        ORG 0x100
start:
        ; 37h: get switch char -> DL
        mov     ax, 0x3700
        int     0x21
        mov     al, dl
        call    putc
        mov     al, ' '
        call    putc
        ; 29h: parse "C:FILE.TXT" en FCB (11 bytes)
        mov     si, path
        mov     di, fcb
        mov     ax, 0x2900
        int     0x21
        mov     si, fcb
        mov     cx, 11
pl:
        lodsb
        call    putc
        loop    pl
        mov     al, ' '
        call    putc
        ; 5Bh: create new TESTNEW.TXT
        mov     dx, newname
        xor     cx, cx
        mov     ah, 0x5B
        int     0x21
        jc      fail
        mov     bx, ax
        ; 6Ah: commit
        mov     ah, 0x6A
        int     0x21
        ; 5Ch: lock 1 byte
        mov     ax, 0x5C00
        xor     cx, cx
        xor     dx, dx
        xor     si, si
        mov     di, 1
        int     0x21
        ; 67h: set handle count
        mov     bx, 30
        mov     ah, 0x67
        int     0x21
        ; 5Eh: machine name
        mov     ax, 0x5E00
        mov     dx, mname
        int     0x21
        mov     si, mname
        mov     cx, 8
mnl:
        lodsb
        call    putc
        loop    mnl
        ; 38h: country info a buffer
        mov     ax, 0x3800
        mov     dx, cinfo
        int     0x21
        mov     al, ' '
        call    putc
        mov     al, '['
        call    putc
        mov     al, byte [cinfo]
        add     al, '0'
        call    putc
        mov     al, ']'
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
path:    db      'C:FILE.TXT', 0
newname: db      'TESTNEW.TXT', 0
fmsg:    db      'FALLO$'
mname:   times 16 db 0
cinfo:   times 34 db 0
fcb:     times 11 db 0
