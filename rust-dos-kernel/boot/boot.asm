; =============================================================================
; rust-dos-kernel :: boot/boot.asm
; Stub Multiboot2 (GRUB, BIOS) -> Long Mode (x86_64) -> kernel_main(magic, info)
;
; GRUB entrega el control en modo protegido de 32 bits, con paging desactivado.
; Este stub:
;   1. Pide a GRUB un framebuffer grafico 1280x720x32 via etiqueta Multiboot2.
;   2. Identifica los primeros 4 GiB con paginas de 2 MiB (PML4/PDPT/4 PD).
;   3. Activa PAE, LME (EFER) y CR0.PG; carga una GDT de 64 bits.
;   4. Salta al codigo Rust (extern "C" kernel_main) con la pila alineada.
; =============================================================================

BITS 32

; -----------------------------------------------------------------------------
; Cabecera Multiboot2 (debe estar alineada a 8 bytes y en los primeros 32 KiB)
; -----------------------------------------------------------------------------
section .multiboot progbits alloc noexec nowrite align=8
mb_header_start:
    dd 0xE85250D6                       ; magic
    dd 0                                ; arquitectura i386
    dd mb_header_end - mb_header_start ; longitud
    dd -(0xE85250D6 + 0 + (mb_header_end - mb_header_start))

    ; Etiqueta tipo 5: solicitud de framebuffer grafico (VESA/VBE via GRUB)
    align 8
    dw 5                                ; type = framebuffer
    dw 0                                ; flags (obligatoria)
    dd 20                               ; size
    dd 1280                             ; width  (pixeles)
    dd 720                              ; height (pixeles)
    dd 32                               ; depth  (bpp)

    ; Etiqueta tipo 0: fin de la cabecera
    align 8
    dw 0
    dw 0
    dd 8
mb_header_end:

; -----------------------------------------------------------------------------
; Codigo de arranque de 32 bits
; -----------------------------------------------------------------------------
section .boot.text progbits alloc exec nowrite align=16
global _start:function
extern kernel_main
extern __bss_start
extern __bss_end

_start:
    cli
    cld

    ; Guardar parametros de GRUB en registros que no toca 'rep stosb'
    mov ebp, eax                        ; magic (debe ser 0x36D76289)
    mov esi, ebx                        ; direccion fisica de la info MB2

    ; Pila temporal (se vuelve a fijar en modo largo)
    mov esp, boot_stack_top

    ; Poner a cero .bss (tablas de paginas, pila, BSS de Rust)
    mov edi, __bss_start
    mov ecx, __bss_end
    sub ecx, edi
    xor eax, eax
    rep stosb

    ; --- Tablas de paginas: identidad 0..4 GiB con paginas de 2 MiB ---------
    ; PML4[0] -> PDPT (P | RW)
    mov edi, pml4
    mov eax, pdpt
    or  eax, 0x03
    mov [edi], eax

    ; PDPT[0..3] -> PD0..PD3 (P | RW)
    mov edi, pdpt
    mov eax, pd0
    or  eax, 0x03
    mov [edi], eax
    mov eax, pd1
    or  eax, 0x03
    mov [edi + 8], eax
    mov eax, pd2
    or  eax, 0x03
    mov [edi + 16], eax
    mov eax, pd3
    or  eax, 0x03
    mov [edi + 24], eax

    ; 2048 entradas PDE de 8 bytes (PD0..PD3 son 4 x 4 KiB = 16 KiB):
    ; cada una mapea 2 MiB -> 4 GiB. Flags: P | RW | PS = 0x83.
    mov edi, pd0
    mov eax, 0x00000083
    xor edx, edx                        ; dword alto de la entrada (64 bits)
    mov ecx, 2048
.fill_pd:
    mov [edi], eax
    mov [edi + 4], edx
    add eax, 0x00200000
    adc edx, 0
    add edi, 8
    loop .fill_pd

    ; --- Activar PAE ---------------------------------------------------------
    mov eax, cr4
    or  eax, (1 << 5)
    mov cr4, eax

    ; CR3 = PML4
    mov eax, pml4
    mov cr3, eax

    ; --- Activar Long Mode en EFER (MSR 0xC0000080) --------------------------
    mov ecx, 0xC0000080
    rdmsr
    or  eax, (1 << 8)                   ; LME
    wrmsr

    ; --- Activar paging (CR0.PG) --------------------------------------------
    mov eax, cr0
    or  eax, (1 << 31)
    mov cr0, eax

    ; --- GDT de 64 bits + salto lejano a modo largo --------------------------
    lgdt [gdt64_ptr]
    jmp 0x08:long_mode_entry

; -----------------------------------------------------------------------------
; Entrada a modo largo (x86_64)
; -----------------------------------------------------------------------------
BITS 64
long_mode_entry:
    mov ax, 0x10                        ; selector de datos 64 bits
    mov ds, ax
    mov es, ax
    mov fs, ax
    mov gs, ax
    mov ss, ax

    mov rsp, boot_stack_top
    and rsp, -16                        ; pila alineada a 16 bytes (SysV)

    mov edi, ebp                        ; arg1 = magic (zero-extend a RDI)
    mov esi, esi                        ; arg2 = info  (zero-extend a RSI)
    xor ebp, ebp                        ; marco base limpio

    call kernel_main

.halt_forever:
    cli
    hlt
    jmp .halt_forever

; -----------------------------------------------------------------------------
; Datos: GDT de 64 bits
; -----------------------------------------------------------------------------
section .rodata progbits alloc noexec nowrite align=8
gdt64:
    dq 0x0000000000000000               ; 0x00: descriptor nulo
    dq 0x00AF9A000000FFFF               ; 0x08: codigo 64 bits (L=1, D=0, G=1)
    dq 0x00CF92000000FFFF               ; 0x10: datos 64 bits (G=1, D=1)
gdt64_end:
gdt64_ptr:
    dw gdt64_end - gdt64 - 1
    dq gdt64

; -----------------------------------------------------------------------------
; BSS: tablas de paginas + pila del kernel (64 KiB)
; -----------------------------------------------------------------------------
section .bss nobits alloc noexec nowrite align=4096
pml4:       resb 4096
pdpt:       resb 4096
pd0:        resb 4096
pd1:        resb 4096
pd2:        resb 4096
pd3:        resb 4096

align 16
boot_stack_bottom:
    resb 65536
boot_stack_top:
