; CAT.COM - abre el fichero indicado en la linea de comandos (PSP:80h)
; o README.TXT por defecto, lo lee byte a byte y lo imprime (nasm)
        cpu 8086
        BITS 16
        ORG 0x100
start:
        ; construir nombre desde la cola de comando
        mov     si, 0x81
        mov     di, namebuf
        mov     cl, [0x80]
        xor     ch, ch
        jcxz    use_default
skip_sp:
        lodsb
        cmp     al, ' '
        jne     copy_first
        loop    skip_sp
        jmp     use_default
copy_first:
        dec     si
copy:
        lodsb
        cmp     al, 13
        je      finish
        stosb
        loop    copy
finish:
        mov     byte [di], 0
        jmp     open
use_default:
        mov     si, defname
        mov     di, namebuf
        mov     cx, 10
        rep     movsb
        mov     byte [di], 0
open:
        mov     dx, namebuf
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
defname: db     'README.TXT'
nf:     db      'Fichero no encontrado', 13, 10, '$'
buf:    db      0
namebuf: times 64 db 0
