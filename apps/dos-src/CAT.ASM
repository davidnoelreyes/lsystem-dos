; CAT.COM - abre README.TXT, lo lee byte a byte y lo imprime (nasm)
; Ejercita INT 21h AH=3Dh/3Fh/3Eh/02h, CMP/JC/JNE/JMP y acceso a memoria.
        cpu 8086
        BITS 16
        ORG 0x100
start:
        mov     dx, fname
        mov     ax, 0x3D00          ; open read-only
        int     0x21
        jc      fail
        mov     bx, ax             ; handle
read_loop:
        mov     ah, 0x3F
        mov     cx, 1
        mov     dx, buf
        int     0x21
        cmp     ax, 1
        jne     close_file
        mov     dl, [buf]
        mov     ah, 0x02
        int     0x21
        jmp     read_loop
close_file:
        mov     ah, 0x3E
        int     0x21
        mov     ax, 0x4C00
        int     0x21
fail:
        mov     dx, nf
        mov     ah, 0x09
        int     0x21
        mov     ax, 0x4C01
        int     0x21
fname:  db      'README.TXT', 0
nf:     db      'README.TXT no encontrado', 13, 10, '$'
buf:    db      0
