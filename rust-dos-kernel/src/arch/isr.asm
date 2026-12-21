; Stubs de IRQ para Hito 3. PIC remapeado a 0x40/0x48.
BITS 64
section .text

global irq0_stub
global irq1_stub
global irq12_stub
global isr_default_stub
global isr_exc_stub
extern rust_irq_handler
extern rust_exception_handler

%macro IRQ_STUB 1
    push rax
    push rbx
    push rcx
    push rdx
    push rsi
    push rdi
    push rbp
    push r8
    push r9
    push r10
    push r11
    mov rdi, %1
    call rust_irq_handler
    pop r11
    pop r10
    pop r9
    pop r8
    pop rbp
    pop rdi
    pop rsi
    pop rdx
    pop rcx
    pop rbx
    pop rax
    iretq
%endmacro

irq0_stub:
    IRQ_STUB 0

irq1_stub:
    IRQ_STUB 1

irq12_stub:
    IRQ_STUB 12

isr_default_stub:
    iretq

%macro EXC_STUB 1
global exc%1_stub
exc%1_stub:
    push rax
    push rbx
    push rcx
    push rdx
    push rsi
    push rdi
    push rbp
    push r8
    push r9
    push r10
    push r11
    mov rdi, %1
    mov rsi, rsp
    call rust_exception_handler
    pop r11
    pop r10
    pop r9
    pop r8
    pop rbp
    pop rdi
    pop rsi
    pop rdx
    pop rcx
    pop rbx
    pop rax
    iretq
%endmacro

EXC_STUB 0
EXC_STUB 1
EXC_STUB 2
EXC_STUB 3
EXC_STUB 4
EXC_STUB 5
EXC_STUB 6
EXC_STUB 7
EXC_STUB 8
EXC_STUB 9
EXC_STUB 10
EXC_STUB 11
EXC_STUB 12
EXC_STUB 13
EXC_STUB 14
EXC_STUB 15
EXC_STUB 16
EXC_STUB 17
EXC_STUB 18
EXC_STUB 19
