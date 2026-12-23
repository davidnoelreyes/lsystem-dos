; CONSOLE.COM - consola DOS real: salida por AH=40h (stdout), entrada de linea
; con AH=0Ah y lectura de stdin con AH=3Fh; ecoa lo leido.
        cpu 8086
        BITS 16
        ORG 0x100
start:
        ; escribir prompt por handle 1 (AH=40h)
        mov     dx, prompt
        mov     cx, prompt_end - prompt
        mov     bx, 1
        mov     ah, 0x40
        int     0x21
        ; leer linea con AH=0Ah
        mov     dx, inbuf
        mov     ah, 0x0A
        int     0x21
        ; convertir CR en '$'
        mov     bl, [inbuf + 1]
        xor     bh, bh
        mov     byte [inbuf + 2 + bx], '$'
        ; imprimir por AH=09h
        mov     dx, echo
        mov     ah, 0x09
        int     0x21
        mov     dx, inbuf + 2
        mov     ah, 0x09
        int     0x21
        ; nueva linea
        mov     dx, nl
        mov     ah, 0x09
        int     0x21
        ; leer 1 byte de stdin con AH=3Fh (espera tecla)
        mov     dx, one
        mov     cx, 1
        mov     bx, 0
        mov     ah, 0x3F
        int     0x21
        ; imprimir el byte leido
        mov     dx, keymsg
        mov     ah, 0x09
        int     0x21
        mov     dl, [one]
        mov     ah, 0x02
        int     0x21
        mov     dx, nl
        mov     ah, 0x09
        int     0x21
        mov     ax, 0x4C00
        int     0x21
prompt: db      'CONSOLE> '
prompt_end:
inbuf:  db      60, 0
        times 62 db 0
echo:   db      'LEIDO: $'
keymsg: db      'TECLA: $'
nl:     db      13, 10, '$'
one:    db      0
