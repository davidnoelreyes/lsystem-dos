; HELLO.COM - demo real 16-bit DOS (nasm)
; Imprime un saludo con INT 21h AH=09h y termina con AH=4Ch.
        cpu 8086
        BITS 16
        ORG 0x100
start:
        mov     dx, msg
        mov     ah, 0x09
        int     0x21
        mov     ax, 0x4C00
        int     0x21
msg:    db      'HELLO from L-SYSTEM DOS (real .COM)!', 13, 10, '$'
