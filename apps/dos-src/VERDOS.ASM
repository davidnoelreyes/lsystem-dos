; VERDOS.COM - imprime la version de DOS via INT 21h AH=30h (nasm)
; AL = version mayor, AH = version menor
        cpu 8086
        BITS 16
        ORG 0x100
start:
        mov     ax, 0x3000
        int     0x21
        mov     cl, al          ; major
        mov     bl, ah          ; minor
        mov     dx, pre
        mov     ah, 0x09
        int     0x21
        ; major
        mov     dl, cl
        add     dl, '0'
        mov     ah, 0x02
        int     0x21
        ; '.'
        mov     dl, '.'
        mov     ah, 0x02
        int     0x21
        ; minor en decimal (0-99)
        mov     al, bl
        xor     ah, ah
        mov     bl, 10
        div     bl              ; AL = decenas, AH = unidades
        mov     cl, ah
        add     al, '0'
        mov     dl, al
        mov     ah, 0x02
        int     0x21
        mov     dl, cl
        add     dl, '0'
        mov     ah, 0x02
        int     0x21
        mov     dx, nl
        mov     ah, 0x09
        int     0x21
        mov     ax, 0x4C00
        int     0x21
pre:    db      'DOS version $'
nl:     db      13, 10, '$'
