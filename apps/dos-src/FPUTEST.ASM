; FPUTEST.COM - prueba la FPU x87 emulada: 1.5+2.25, 10/4, FLD1/FLDZ/FADD st1
        BITS 16
        ORG 0x100
start:
        finit
        fld     dword [a]      ; 1.5
        fadd    dword [b]      ; + 2.25 = 3.75
        fistp   word [r]       ; -> 3
        mov     al, [r]
        add     al, '0'
        call    putc
        fld     dword [c]      ; 10.0
        fdiv    dword [d]      ; / 4.0 = 2.5
        fistp   word [r]       ; -> 2
        mov     al, [r]
        add     al, '0'
        call    putc
        fld1                   ; st0 = 1.0
        fldz                   ; st0 = 0.0, st1 = 1.0
        fadd    st1            ; st0 = 0 + 1 = 1
        fistp   word [r]       ; -> 1
        mov     al, [r]
        add     al, '0'
        call    putc
        mov     ax, 0x4C00
        int     0x21
putc:
        mov     ah, 0x0E
        mov     bx, 0x0007
        int     0x10
        ret
a:      dd      1.5
b:      dd      2.25
c:      dd      10.0
d:      dd      4.0
r:      dw      0
