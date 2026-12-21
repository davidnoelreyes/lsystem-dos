; =============================================================================
; rust-dos-kernel :: dos/int21.asm
; Stub de la interrupcion INT 21h en modo largo.
;
; Guarda los registros visibles para DOS en una estructura Regs (misma
; disposicion que dos::regs::Regs), llama a rust_int21_handler(&mut Regs) y
; restaura los registros antes de IRETQ. El vector 0x21 se instala en la IDT
; con DPL=3 para que `int 0x21` desde Rust (o desde futuro codigo emulado)
; llegue aqui.
;
; Disposicion de Regs (88 bytes, offsets en decimal):
;   0 rax | 8 rbx | 16 rcx | 24 rdx | 32 rsi | 40 rdi | 48 rbp
;  56 rsp | 64 rflags | 72 ds | 80 es
; =============================================================================

BITS 64
section .text

global int21_stub
global spurious_stub
extern rust_int21_handler

RAX_OFF  equ 0
RBX_OFF  equ 8
RCX_OFF  equ 16
RDX_OFF  equ 24
RSI_OFF  equ 32
RDI_OFF  equ 40
RBP_OFF  equ 48
RSP_OFF  equ 56
FLAGS_OFF equ 64
DS_OFF   equ 72
ES_OFF   equ 80
REGS_SIZE equ 88

; La CPU apila RIP/CS/RFLAGS/RSP/SS (40 bytes) antes de entrar. Reservamos
; 88 bytes para Regs + 16 de padding: 104 en total, multiplo de 16, por lo
; que RSP queda alineado a 16 antes de `call` (ABI SysV).
FRAME_OFF      equ 104
CPU_FLAGS_OFF  equ FRAME_OFF + 16
CPU_RSP_OFF    equ FRAME_OFF + 24

int21_stub:
    sub rsp, FRAME_OFF

    mov [rsp + RAX_OFF], rax
    mov [rsp + RBX_OFF], rbx
    mov [rsp + RCX_OFF], rcx
    mov [rsp + RDX_OFF], rdx
    mov [rsp + RSI_OFF], rsi
    mov [rsp + RDI_OFF], rdi
    mov [rsp + RBP_OFF], rbp

    ; RSP del usuario (antes de que la CPU apilara el marco).
    mov rax, [rsp + CPU_RSP_OFF]
    mov [rsp + RSP_OFF], rax

    ; RFLAGS original: el handler podra activar/limpiar CF para senalar error.
    mov rax, [rsp + CPU_FLAGS_OFF]
    mov [rsp + FLAGS_OFF], rax

    ; DS/ES reales del nucleo (selectores planos 0x10). No se modifican:
    ; las llamadas con punteros DS:DX se prueban con el despachador Rust
    ; directo, donde los segmentos se interpretan como seg:off real-mode.
    xor eax, eax
    mov ax, ds
    mov [rsp + DS_OFF], rax
    xor eax, eax
    mov ax, es
    mov [rsp + ES_OFF], rax

    mov rdi, rsp
    call rust_int21_handler

    ; Restaurar registros DOS (AX/DX pueden haber sido modificado por el
    ; servicio; el resto se preserva segun la convencion INT 21h).
    mov rax, [rsp + RAX_OFF]
    mov rbx, [rsp + RBX_OFF]
    mov rcx, [rsp + RCX_OFF]
    mov rdx, [rsp + RDX_OFF]
    mov rsi, [rsp + RSI_OFF]
    mov rdi, [rsp + RDI_OFF]
    mov rbp, [rsp + RBP_OFF]

    push qword [rsp + FLAGS_OFF]
    popfq

    add rsp, FRAME_OFF
    iretq

; Vectores no utilizados: no hacen nada y se limitan a retornar. Las
; interrupciones de hardware siguen deshabilitadas en este hito.
spurious_stub:
    iretq
