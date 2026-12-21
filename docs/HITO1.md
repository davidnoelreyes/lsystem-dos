# Hito 1 — Arranque, consola, ATA y FAT12/16/32

## Qué incluye (todo compilable y funcional)

1. **Estructura del proyecto** (`/DATOS/msdos`):
   - `rust-dos-kernel/`: crate binario `no_std`/`no_main` con stub NASM,
     `linker.ld`, `.cargo/config.toml` y módulos Rust.
   - `win11-shell/`: crate biblioteca `no_std` (color, `PixelFormat`,
     geometría y tema Windows 11) ya consumido por el framebuffer del kernel.
   - `scripts/`: `env.sh`, `setup-toolchain.sh`, `build.sh`, `run.sh`,
     `smoke-test.sh`.
   - `fdos-kernel-src/`: copia de referencia de `FDOS/kernel` analizada.
   - `assets/font8x16.bin`: fuente bitmap 8×16 (VGA/IBM, 4096 B).
2. **Arranque**: GRUB2 (BIOS, Multiboot2) → stub 32 bits → tablas de página
   de 4 niveles (identidad 0..4 GiB con páginas de 2 MiB) → modo largo x86_64
   → `kernel_main(magic, info)`.
3. **Vídeo**: framebuffer lineal VESA/VBE 1280×720×32 solicitado en la
   cabecera Multiboot2; consola de texto con colores, ajuste de línea, scroll
   y eco simultáneo en COM1 (115200 8N1).
4. **Disco**: driver ATA PIO (IDENTIFY + READ SECTORS LBA28) sobre el maestro
   primario IDE (`0x1F0`).
5. **FAT**: parser FAT12/FAT16/FAT32 que lee el BPB, calcula la geometría,
   detecta el tipo por número de clusters, lee entradas FAT de 12/16/32 bits,
   recorre cadenas de clusters y enumera el directorio raíz (región fija para
   FAT12/16 o cadena desde `root_cluster` para FAT32), incluyendo nombres
   largos VFAT (LFN).
6. **Salida esperada** en pantalla y en COM1: cabecera, datos de Multiboot2
   (framebuffer, memoria, línea de comandos), modelo/capacidad del disco ATA,
   parámetros FAT y tabla del directorio raíz con nombres, tamaños y
   atributos; termina en `HLT`.

## Cómo compilar y arrancar

Todo se hace dentro de `/DATOS/msdos`:

```bash
cd /DATOS/msdos

# 1) (Ya ejecutado en este entorno) toolchain Rust local + target bare-metal
./scripts/setup-toolchain.sh

# 2) Compilar kernel, crear build/fat.img (FAT32 64 MiB) e ISO GRUB
./scripts/build.sh

# 3) Arrancar en QEMU (ventana gráfica si hay DISPLAY; si no, headless)
./scripts/run.sh

# Variantes
./scripts/run.sh --headless                 # serie por stdout, sin ventana
./scripts/run.sh --screenshot build/shot.ppm
./scripts/smoke-test.sh                     # prueba automática no interactiva

# Probar FAT16 (32 MiB) y FAT12 (disquete 1.44 MiB)
FAT_KIND=16 FAT_MB=32 ./scripts/build.sh && ./scripts/run.sh
FAT_KIND=12 ./scripts/build.sh && ./scripts/run.sh
```

Comando QEMU exacto (sin el script):

```bash
qemu-system-x86_64 -accel kvm -cpu host -m 256 -machine pc \
  -drive file=build/fat.img,format=raw,if=ide,index=0,media=disk \
  -cdrom build/rust-dos.iso -boot d -vga std -no-reboot -serial stdio
```

Sin KVM cambia `-accel kvm -cpu host` por `-accel tcg,thread=multi`. Si se
quiere ventana gráfica y el entorno no tiene `DISPLAY`, omitir
`-display none` no es suficiente: hace falta un servidor X/Wayland; en
headless usar `-display none -serial file:build/serial.log` (como hace
`run.sh`).

## Verificación realizada en este entorno

- `rustc 1.100.1`, `cargo 1.100.1`, target `x86_64-unknown-none`,
  `QEMU 10.0.13`, `GRUB 2.12-9+deb13u4`, `NASM 2.16.03`, KVM accesible.
- `./scripts/build.sh` → `build/rust-dos.iso` (≈10 MB) y `build/fat.img`.
- `./scripts/smoke-test.sh` → `[smoke] OK` con los marcadores:
  - `Multiboot2 validado (GRUB BIOS) y transicion a Long Mode x86_64 completada.`
  - `Framebuffer VESA/VBE: 1280x720x32 bpp, pitch 5120 B, LFB 0xFD000000, RGB directo.`
  - `Memoria disponible (mapa Multiboot2): 260992 KiB por encima de 1 MiB.`
  - `ATA primario maestro: "QEMU HARDDISK" - 131072 sectores LBA28 (65536 KiB).`
  - `Volumen FAT montado: FAT32 | 512 B/sector, 1 sectores/cluster, 129022 clusters, 131072 sectores totales, 2 FAT(s).`
  - `Directorio raiz leido: 6 entradas (3 directorios, 3 archivos, 378 bytes en archivos).`
- Matriz FAT probada arrancando la ISO en QEMU/KVM con cada imagen:

  | Imagen | Tipo detectado | Clusters | Entradas raíz |
  |---|---|---:|---:|
  | FAT32 64 MiB | FAT32 | 129 022 | 6 (con LFN `Notas de la version 0.1.txt`) |
  | FAT16 32 MiB | FAT16 | 64 995 | 6 |
  | FAT12 1.44 MiB | FAT12 | 2 847 | 6 |

- Captura de pantalla: `./scripts/run.sh --screenshot build/shot.ppm` genera
  un PPM 1280×720; se comprobó que el fondo es `#0B1220` y que las celdas de
  texto (8×16 px) contienen los glifos en los colores esperados.

## Limitaciones conocidas del Hito 1 (por diseño, superadas en el Hito 2)

Las limitaciones de lectura, IDT y `HLT` se resolvieron en el Hito 2
(`docs/HITO2.md`); se conservan aquí como estado del Hito 1.

- Solo **lectura**: no hay apertura/escritura de ficheros ni subdirectorios
  (llegarán con el Hito 2; el listado actual es de la raíz).
- ATA PIO con sondeo y LBA28 (hasta 128 GiB); sin IRQ, DMA ni LBA48.
- Sin asignador de memoria dinámica ni interrupciones (IDT/PIC); el sistema
  queda en `HLT` al terminar el informe.
- El framebuffer debe ser RGB directo de 32 bpp con dirección < 4 GiB (QEMU
  `-vga std` cumple); la ISO generada es BIOS-only (GRUB EFI usaría la misma
  etiqueta Multiboot2 si se añade `grub-efi-amd64-bin`).
- La emulación de programas DOS (`.COM`/`.EXE`) y la GUI pertenecen a los
  hitos 2–4; la architectura y los módulos previstos están documentados en
  `docs/02-arquitectura-rust.md`.

## Siguiente hito (2) — completado

El Hito 2 está implementado y verificado; véase `docs/HITO2.md`. Resumen de lo
que se añadió sobre esta base:

- Tabla de despacho `INT 21h` en Rust (`dos/regs.rs`, `dos/int21.rs`).
- FAT con handles: abrir/leer/cerrar, crear/escribir/borrar, mkdir/rmdir,
  rename, SFT y caché de sectores.
- Fechas DOS, memoria MCB (48h/49h/4Ah) y vectores (25h/35h).
