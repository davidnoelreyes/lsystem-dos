; FCBTEST.COM - capa FCB portada de FreeDOS: create/write/close/open/read/
; file-size/rename/delete (nasm, COM de 16 bits)
        cpu 8086
        BITS 16
        ORG 0x100
start:
        mov     byte [step], '0'
        ; DTA -> buf
        mov     dx, buf
        mov     ah, 0x1A
        int     0x21
        ; llenar buf con 'A'
        mov     di, buf
        mov     cx, 128
        mov     al, 'A'
        cld
        rep     stosb
        mov     byte [step], '1'
        ; crear FCBTEST.DAT (FCB create 16h)
        mov     dx, fcb
        mov     ah, 0x16
        int     0x21
        cmp     al, 0
        jne     fail
        mov     byte [step], '2'
        ; escribir registro secuencial (15h)
        mov     dx, fcb
        mov     ah, 0x15
        int     0x21
        cmp     al, 0
        jne     fail
        ; cerrar (10h)
        mov     dx, fcb
        mov     ah, 0x10
        int     0x21
        mov     byte [step], '4'
        ; reabrir (0Fh)
        mov     dx, fcb
        mov     ah, 0x0F
        int     0x21
        cmp     al, 0
        jne     fail
        mov     byte [step], '5'
        ; DTA -> buf2 y leer secuencial (14h)
        mov     dx, buf2
        mov     ah, 0x1A
        int     0x21
        mov     dx, fcb
        mov     ah, 0x14
        int     0x21
        cmp     al, 0
        jne     fail
        mov     al, [buf2]
        call    putc
        ; tamano de fichero (23h) -> random record 1
        mov     dx, fcb
        mov     ah, 0x23
        int     0x21
        mov     al, [fcb + 0x21]
        add     al, '0'
        call    putc
        mov     byte [step], '7'
        ; renombrar a FCBTEST.OLD (17h; nuevo nombre en fcb+0x11)
        mov     si, newname
        mov     di, fcb + 0x11
        mov     cx, 11
        cld
        rep     movsb
        mov     dx, fcb
        mov     ah, 0x17
        int     0x21
        cmp     al, 0
        jne     fail
        ; tras renombrar, el FCB conserva el nombre viejo: copiar el nuevo
        mov     si, fcb + 0x11
        mov     di, fcb + 0x01
        mov     cx, 11
        cld
        rep     movsb
        mov     byte [step], '8'
        ; borrar (13h)
        mov     dx, fcb
        mov     ah, 0x13
        int     0x21
        cmp     al, 0
        jne     fail
        mov     ax, 0x4C00
        int     0x21
fail:
        mov     al, [step]
        call    putc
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
fmsg:   db      'FALLO$'
newname: db     'FCBTEST ', 'OLD'
step:   db      '0'
fcb:    db      0, 'FCBTEST ', 'DAT'
        times 25 db 0
buf:    times 128 db 0
buf2:   times 128 db 0
