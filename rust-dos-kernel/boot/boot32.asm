; boot32.asm - Entrada Multiboot2 para rust-dos-kernel (modo protegido 32-bit).
; NASM, ELF32. GRUB carga el ELF, deja CPU en protected mode 32-bit.
BITS 32

section .multiboot
align 8
mb2_header_start:
    dd 0xE85250D6
    dd 0
    dd mb2_header_end - mb2_header_start
    dd -(0xE85250D6 + 0 + (mb2_header_end - mb2_header_start))

    ; Framebuffer tag
    align 8
    dw 5
    dw 0
    dd 20
    dd 1280
    dd 720
    dd 32

    ; end tag
    align 8
    dw 0
    dw 0
    dd 8
mb2_header_end:

section .bss
align 16
global stack_bottom
global stack_top
stack_bottom:
    resb 65536
stack_top:

section .boot.text
global _start
extern kernel_main
extern __bss_start
extern __bss_end

_start:
    cli
    mov esp, stack_top

    ; guardar magic/info (Multiboot2: EAX=magic, EBX=info)
    push ebx
    push eax

    ; limpiar BSS
    mov edi, __bss_start
    mov ecx, __bss_end
    sub ecx, edi
    xor eax, eax
    shr ecx, 2
    rep stosd

    call kernel_main

.hang:
    cli
    hlt
    jmp .hang
