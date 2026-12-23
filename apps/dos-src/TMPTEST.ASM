; TMPTEST.COM - prueba 5Ah (create temp), 32h (DPB), 52h (List of Lists),
; 69h (serial de volumen) de nuestro kernel (nasm, 8086)
        cpu 8086
        BITS 16
        ORG 0x100
start:
        ; 5Ah: crear fichero temporal
        mov     dx, tmpl
        xor     cx, cx
        mov     ah, 0x5A
        int     0x21
        jc      fail
        mov     [handle], ax
        ; imprimir nombre generado
        mov     si, tmpl
        call    puts
        ; cerrar (3Eh)
        mov     bx, [handle]
        mov     ah, 0x3E
        int     0x21
        ; borrar (41h)
        mov     dx, tmpl
        mov     ah, 0x41
        int     0x21
        mov     al, ' '
        call    putc
        ; 32h: DPB de C:
        mov     dl, 3
        mov     ah, 0x32
        int     0x21
        mov     al, [bx + 3]      ; bytes/sector (alto)
        call    hex
        mov     al, [bx + 2]      ; bytes/sector (bajo)
        call    hex
        mov     al, ' '
        call    putc
        ; 52h: List of Lists -> primer DPB
        mov     ah, 0x52
        int     0x21
        mov     ax, [bx + 2]
        call    hexw
        mov     al, ' '
        call    putc
        ; 69h: serial de volumen
        mov     ax, 0x6900
        mov     bx, 3
        int     0x21
        mov     ax, bx
        call    hexw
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
puts:
        lodsb
        test    al, al
        jz      .done
        call    putc
        jmp     puts
.done:  ret
hex:    ; AL -> dos digitos hex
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
hexw:   ; AX -> cuatro digitos hex
        push    ax
        mov     al, ah
        call    hex
        pop     ax
        call    hex
        ret
handle: dw      0
tmpl:   db      'TMP0000.TXT', 0
fmsg:   db      'FALLO$'
