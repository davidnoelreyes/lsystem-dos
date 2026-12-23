; MZDEMO.ASM - demo real MZ .EXE (nasm, sin ORG: imagen relativa al load segment)
; Convencion DOS para .EXE: al entrar DS=ES=PSP, asi que el programa fija DS=CS.
; Imprime una linea por INT 21h/09h y otra por INT 10h/0Eh (teletype BIOS).
        cpu 8086
        BITS 16
start:
        mov     ax, cs
        mov     ds, ax
        mov     dx, msg
        mov     ah, 0x09
        int     0x21
        mov     si, msg2
tloop:
        lodsb
        cmp     al, '$'
        je      done
        mov     ah, 0x0E
        mov     bx, 0x0007
        int     0x10
        jmp     tloop
done:
        mov     ax, 0x4C00
        int     0x21
msg:    db      'MZ EXE ejecutado de verdad!', 13, 10, '$'
msg2:   db      'MZ + INT10h teletype OK!', 13, 10, '$'
