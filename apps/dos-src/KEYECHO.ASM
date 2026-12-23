; KEYECHO.COM - lee teclas con INT 16h y las ecoa con INT 10h hasta ESC
        cpu 8086
        BITS 16
        ORG 0x100
start:
        mov     ax, 0x0003          ; modo texto 80x25
        int     0x10
loop:
        mov     ah, 0x00
        int     0x16               ; espera tecla (bloqueante)
        cmp     al, 27
        je      done
        mov     ah, 0x0E
        mov     bx, 0x0007
        int     0x10               ; teletype
        jmp     loop
done:
        mov     ax, 0x4C00
        int     0x21
