OUTPUT_FORMAT(elf64-x86-64)
OUTPUT_ARCH(i386:x86-64)
ENTRY(_start)

/* rust-dos-kernel: kernel identity-mapped at 1 MiB.
 * GRUB (multiboot2) loads the ELF64 image; boot.asm switches to Long Mode
 * with 2 MiB pages mapping the first 4 GiB, so every physical address
 * (multiboot info, framebuffer LFB, kernel BSS) is directly reachable.
 */
SECTIONS
{
    . = 1M;
    __kernel_start = .;

    .multiboot ALIGN(8) :
    {
        KEEP(*(.multiboot))
    }

    .text ALIGN(4096) :
    {
        KEEP(*(.boot.text))
        *(.text .text.*)
    }

    .rodata ALIGN(4096) :
    {
        *(.rodata .rodata.*)
    }

    .data ALIGN(4096) :
    {
        *(.data .data.*)
    }

    .bss ALIGN(4096) :
    {
        __bss_start = .;
        *(COMMON)
        *(.bss .bss.*)
        __bss_end = .;
    }

    __kernel_end = .;

    /DISCARD/ :
    {
        *(.eh_frame*)
        *(.comment)
        *(.note*)
        *(.gcc_except_table*)
    }
}
