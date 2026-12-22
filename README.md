# L-SYSTEM DOS (rust-dos-kernel)

Núcleo Rust `no_std` inspirado en FreeDOS + shell gráfica estilo Windows 11.

Proyecto en dos capas dentro de `/DATOS/msdos`:

- **Capa 1 — `rust-dos-kernel`**: núcleo `#![no_std]`/`#![no_main]` para
  x86_64 arrancado con Multiboot2 (GRUB BIOS, framebuffer VESA/VBE), con
  consola gráfica + serie, driver ATA PIO (lectura y escritura), parser y
  escritor FAT12/FAT16/FAT32 con LFN, sonda NTFS (solo lectura), IDT/IRQ,
  PIC/PIT, PS/2 teclado+ratón y subsistema `INT 21h` en Rust con handles,
  MCB y PSP. La lógica está portada/inspirada en `FDOS/kernel`
  (`fatfs.c`, `fatdir.c`, `fattab.c`, `inthndlr.c`, `memmgr.c`, `hdr/fat.h`).
- **Capa 2 — `win11-shell`**: biblioteca `no_std` (color, geometría, tema
  Mica/Acrylic) usada por la UI gráfica del kernel (escritorio estilo Windows
  11, barra de tareas, menú Inicio, ventanas, explorador FAT y terminal DOS).

Estado actual (verificado por `scripts/smoke-test.sh`):
- **Hito 1**: completado (arranque, LFB/serie, ATA, FAT12/16/32).
- **Hito 2**: completado (`INT 21h` real, handles, DTA, MCB/PSP, escritura FAT).
- **Hito 3**: base completada (PIC remapeado, PIT 100 Hz, PS/2 IRQ1/IRQ12,
  escritorio gráfico, WM básico con ventanas/drag/foco/Inicio/explorador FAT).
- **Hito 4**: base completada (emulador 8086 ejecuta `.COM` vía `INT 21h`
  AH=09h/4Ch); ejecución/compatibilidad DOS ampliable.
- **NTFS**: detección y listado de raíz en solo lectura (MFT scan).
- **USB**: scaffolding Rust (UHCI/PCI scan + política `USBGUARD.CNF`); entrada
  real actual por PS/2.

## Inicio rápido

```bash
cd /DATOS/msdos

# Toolchain Rust local en /DATOS/msdos/.toolchain (ya instalado aquí;
# ejecuta esto solo si partes de un entorno sin Rust):
./scripts/setup-toolchain.sh

# Compila kernel + imagen FAT (FAT32 64 MiB) + ISO arrancable GRUB
./scripts/build.sh

# Arranca en QEMU (ventana gráfica si hay DISPLAY; si no, headless)
./scripts/run.sh

# Prueba automática (sin ventana), captura y variantes de FAT
./scripts/smoke-test.sh
./scripts/run.sh --screenshot build/shot.ppm
FAT_KIND=16 FAT_MB=32 ./scripts/build.sh && ./scripts/run.sh
FAT_KIND=12 ./scripts/build.sh && ./scripts/run.sh
```

### Comando QEMU exacto

```bash
qemu-system-x86_64 -accel kvm -cpu host -m 256 -machine pc \
  -drive file=build/fat.img,format=raw,if=ide,index=0,media=disk \
  -cdrom build/rust-dos.iso -boot d -vga std -no-reboot -serial stdio
```

Si `/dev/kvm` no es accesible, usa `-accel tcg,thread=multi`. En un entorno
sin servidor gráfico añade `-display none` (y `-serial file:build/serial.log`
o `-serial stdio`), tal como hace `scripts/run.sh`.

## Qué se ve al arrancar

En framebuffer 1280×720×32 (y espejo por COM1):

1. Cabecera de `rust-dos-kernel` y detección Multiboot2/VBE/memoria.
2. Detección ATA primario maestro y montaje FAT (o sonda NTFS cuando aplica).
3. Listado de directorio raíz FAT (8.3 + LFN).
4. Hito 2: selftest `INT 21h` real + creación de `C:\INT21.TXT`.
5. Hito 3: init PIC/PIT/PS/2, STI y paso a escritorio gráfico (WM básico).
6. En la imagen FAT de smoke se crea también `C:\EMU86.COM` y se valida la
   base del emulador 8086 (`.COM`, INT 21h AH=09h/4Ch).

## NTFS (solo lectura)
- Módulo: `rust-dos-kernel/src/fs/ntfs.rs` (inspirado en ntfsprogs/libntfs).
- Prueba: `python3 scripts/make-ntfs-test-image.py build/ntfs.img` + `./scripts/smoke-test.sh`.
- Doc: `docs/NTFS.md`.

## Soporte 32/64-bit
- **x86_64 (64-bit)**: ruta principal/verificada (`scripts/build.sh`, Multiboot2 + long mode).
- **i686 (32-bit)**: scaffolding (`boot/boot32.asm`, `linker32.ld`, `i686-rust-dos.json`, `scripts/build-32.sh`, `arch/idt.rs` con stub para x86). Requiere target `i686-unknown-none`.

## Estructura del repositorio

```
/DATOS/msdos/
├── README.md
├── Makefile
├── docs/                         análisis, arquitectura, hitos, NTFS
├── fdos-kernel-src/              referencia FDOS/kernel (GPL v2)
├── assets/font8x16.bin
├── rust-dos-kernel/
│   ├── boot/boot.asm             Multiboot2 + long mode
│   ├── dos/int21.asm             stub INT 21h (real mode gate -> handler Rust)
│   ├── src/
│   │   ├── main.rs               arranque + orquestación de hitos
│   │   ├── arch/                 io/cpu/serial/idt/pic/pit/isr
│   │   ├── drivers/              ata/fb/ps2
│   │   ├── fs/                   fat.rs + ntfs.rs
│   │   ├── dos/                  int21/regs/mcb/psp/emu86
│   │   ├── ui/                   escritorio/WM/explorador/terminal
│   │   ├── input/                capa de entrada unificada
│   │   └── usb/                  uhci + política USBGuard (scaffolding)
│   └── src/arch/isr.asm
├── win11-shell/                  color/geom/theme (no_std)
├── scripts/                      build/run/smoke/setup-toolchain/make-ntfs-test-image
├── .toolchain/                   Rust local (no versionado)
├── target/                       artefactos Rust (no versionado)
└── build/                        iso/img/logs/capturas (no versionado)
```

## Estado de fases e hitos

| Fase / Hito | Estado |
|---|---|
| Fase 1 · Análisis de `FDOS/kernel` | Completada (`docs/01-analisis-fdos.md`) |
| Fase 2 · Arquitectura C/ASM → Rust | Aplicada (`docs/02-arquitectura-rust.md`) |
| Fase 3 · Build + imagen FAT + ISO + QEMU/KVM | Completada (`scripts/`, `Makefile`) |
| Hito 1 · Arranque, consola LFB/serie, ATA, FAT12/16/32 | **Completado y verificado** |
| Hito 2 · `INT 21h`, FAT con handles/escritura, MCB, PSP | **Completado y verificado** |
| Hito 3 · PIC/PIT, PS/2, escritorio gráfico, WM básico | **Base completada y verificada** (pulido/USB HID real pendiente) |
| Hito 4 · Emulador 8086 `.COM`/`.EXE` + integración DOS | **Base completada y verificada** (compatibilidad ampliable) |
| Extra · NTFS solo lectura | **Detección + listado raíz verificado** |

## Licencias y créditos

- Referencia: FreeDOS kernel (`FDOS/kernel`), derivado de DOS-C (Pat
  Villani), **GPL v2**. Este proyecto se distribuye bajo **GPL-2.0-or-later**.
- Fuente 8×16: `lib/fonts/font_8x16.c` del kernel Linux (GPL-2.0), generada a
  partir de la ROM de fuentes VGA.
- La implementación Rust es original e inspirada en la semántica de FDOS.
