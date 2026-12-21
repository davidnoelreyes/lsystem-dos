# Arquitectura de transición C/ASM → Rust y plan de hitos (Fase 2)

## 1. Vista general: dos capas desacopladas

```
┌────────────────────────────────────────────────────────────────────────────┐
│ Capa 2 · win11-shell  (crate no_std, sin dependencias externas)            │
│  · Widgets y shell con estética Windows 11: barra de tareas, Inicio,       │
│    ventanas redondeadas, Explorador de archivos, Terminal DOS              │
│  · Compositor 2D: z-order, dirty rectangles, arrastre, hover               │
│  · Render software: relleno, alpha blending, esquinas redondeadas (AA),    │
│    sombras 9-slice, desenfoque simulando Mica/Acrylic                      │
│  · Recibe un framebuffer (u32 LFB) y un flujo de eventos de entrada         │
├────────────────────────────────────────────────────────────────────────────┤
│ Capa 1 · rust-dos-kernel  (bin no_std/no_main, x86_64-unknown-none)        │
│  · boot/boot.asm: Multiboot2 → tablas de página → Long Mode                │
│  · arch/: io, cpu, serial, (H3: gdt/idt/pic/pit)                           │
│  · drivers/: ata PIO, fb/LFB, (H3: ps2 teclado+ratón, cursor)              │
│  · fs/: FAT12/16/32 (H1: montar+raíz+LFB; H2: ficheros/escritura)          │
│  · dos/: INT 21h/2Fh en Rust (H2) + emulador 8086 para .COM/.EXE (H4)      │
│  · mem/ y task/: MCB/PSP/EXEC (H2–H4)                                      │
└────────────────────────────────────────────────────────────────────────────┘
        ▲ GRUB2 (BIOS/UEFI)                          ▲ QEMU/KVM
        │ Multiboot2 + LFB VESA/VBE (o GOP)          │ -vga std, IDE, PS/2
```

## 2. Capa 1: `rust-dos-kernel`

### 2.1 Target y arranque
- Target `x86_64-unknown-none` (Rust estable, `core` precompilado), edición
  2021, `panic = "abort"`, `relocation-model = "static"`, enlazado con
  `rust-lld` y `rust-dos-kernel/linker.ld`.
- `boot/boot.asm` (NASM) contiene la cabecera **Multiboot2** (magic
  `0xE85250D6`) con la etiqueta de solicitud de framebuffer (tipo 5:
  1280×720×32) y la etiqueta fin. GRUB entrega el control en modo protegido
  de 32 bits con `EAX = 0x36D76289`, `EBX = dirección de la información`.
- El stub:
  1. guarda `magic`/`info`, pone a cero `.bss`;
  2. construye PML4 → PDPT → 4 PD con 2048 entradas de 8 bytes
     (`P|RW|PS = 0x83`, páginas de 2 MiB) que identifican **0..4 GiB**;
  3. activa `CR4.PAE`, `EFER.LME` (MSR `0xC0000080`) y `CR0.PG`;
  4. carga una GDT de 64 bits y salta con `jmp 0x08:long_mode_entry`;
  5. llama a `kernel_main(magic: u32, info: u32)` con pila de 64 KiB alineada
     a 16 bytes (ABI System V) y entra en `cli; hlt` si retorna.
- Mapa de memoria resultante: kernel en `0x100000` (`.multiboot`, `.text`,
  `.rodata`, `.data`, `.bss`), tablas de página y pila en `.bss`
  (`~0x109000..0x11F000`), información Multiboot2 y LFB identidad mapeados.

### 2.2 Módulos actuales (Hitos 1 y 2)
| Módulo | Responsabilidad | `unsafe` |
|---|---|---|
| `src/boot.rs` | Parseo de etiquetas Multiboot2: framebuffer (8), mapa de memoria (6), línea de comandos (1) | Lecturas `read_unaligned` sobre la estructura del cargador |
| `src/drivers/fb.rs` | LFB 32 bpp: `clear`, `put_pixel`, `fill_rect`, `draw_glyph`, `draw_text`, `scroll_up` | Escrituras volátiles al MMIO del framebuffer |
| `src/font.rs` | Fuente bitmap 8×16 (256 glifos, 4096 B) | — |
| `src/arch/serial.rs` | UART 16550 COM1 a 115200 8N1 | `in`/`out` |
| `src/arch/io.rs` | `inb/inw/outb/outw` | Instrucciones de E/S |
| `src/console.rs` | Consola de texto sobre LFB con scroll, colores y eco serie | — |
| `src/drivers/ata.rs` | IDENTIFY + lectura/escritura PIO LBA28 del maestro primario | `in`/`out`/`insw` |
| `src/fs/fat.rs` | BPB, detección FAT12/16/32, entrada FAT, cadenas, LFN, lectura/escritura de ficheros, asignación de clusters, directorios | — |
| `src/arch/idt.rs` | IDT de 256 entradas; vector `0x21` DPL=3 | `lidt` |
| `dos/int21.asm` | Stub de INT 21h: guarda `Regs`, llama al handler Rust, `IRETQ` | Modo largo, marco de interrupción |
| `src/dos/regs.rs` | `Regs` `#[repr(C)]`, accesores y `int 0x21` en línea | `asm!` |
| `src/dos/int21.rs` | Dispatch AH, 42 servicios, handles/DTA/búsqueda/estado DOS | Acceso volátil a punteros `seg:off` simulados |
| `src/dos/mcb.rs` | Arena MCB de 64 KiB: first-fit, split, coalesce, resize, free | Escrituras no alineadas dentro del arena |
| `src/dos/psp.rs` | PSP mínimo de 256 bytes | — |
| `src/main.rs` | Secuencia de arranque e informes de los hitos 1 y 2 | — |
| `win11-shell` | `Color`, `PixelFormat`, `Point/Size/Rect`, paleta `theme` | — |

### 2.3 Módulos previstos (hitos 3–4)
- `intr/`: IDT de 64 bits (ya instalada en el Hito 2 en `arch/idt.rs`),
  remapeo del PIC 8259, PIT (IRQ0) para reloj y animaciones, IRQ1 teclado,
  IRQ12 ratón. Nota: el PIC **no** se remapea al 0x20 porque IRQ1 colisionaría
  con el vector DOS 0x21; se deja IF=0 hasta el Hito 3.
- `drivers/ps2.rs`: teclado y ratón PS/2 (puerto 0x64/0x60, stream mode,
  paquetes de 3 bytes, traducción a eventos `KeyEvent`/`MouseEvent`).
- `fs/fat.rs` (hecho en el Hito 2): apertura/lectura/escritura/creación/borrado,
  mkdir/rmdir, rename de nombres 8.3. Pendiente: SFT de handles, caché de
  sectores y FSInfo FAT32.
- `dos/regs.rs`, `dos/int21.rs` (**hecho en el Hito 2**): `Regs` `#[repr(C)]`
  de 88 bytes, tabla `match AH` con 42 servicios implementados (00h,01h,02h,
  06h,09h,0Ah,0Bh,0Ch,0Eh,19h,1Ah,21h,25h,2Ah–2Dh,2Fh,30h,33h,35h,36h,
  39h–43h,48h,49h,4Ah,4Ch,4Eh,4Fh,54h,55h,62h), códigos de error DOS
  (`hdr/error.h`) y `int 0x21` real probado a través de la IDT. Pendiente:
  servicios de teclado (07h,08h,0Dh), redirección (45h–47h), exec (4Bh),
  y LFN (71h).
- `dos/mcb.rs` (**hecho en el Hito 2**): arena de memoria convencional
  simulada con MCB (`'M'`/`'Z'`, párrafos, PSP propietario) para 48h/49h/4Ah;
  `mem/pmm.rs` usará el mapa Multiboot2 para un asignador de marcos.
- `dos/psp.rs` (PSP mínimo hecho en el Hito 2), `task/exec.rs`: PSP de 256
  bytes, entorno, carga de `.COM`
  (en `PSP:0x100`) y `.EXE` (cabecera MZ + reubicaciones) dentro de un espacio
  DOS emulado.
- `dos/emu86.rs`: intérprete del subconjunto 8086 (registros 16 bits, flags,
  segmentos `seg*16+off`, memoria de 1 MiB del arena DOS). Las instrucciones
  `INT n` se interceptan y se despachan al servicio Rust correspondiente
  (`INT 21h`, `INT 20h`/`4Ch` para terminar, etc.). **Motivo**: x86_64 en modo
  largo no soporta VM86; un monitor V86 obligaría a abandonar el modo largo.
  El intérprete es portable, depurable y suficiente para utilidades clásicas.

### 2.4 Reglas de aislamiento de `unsafe`
- Permitido solo en: `boot/boot.asm`, `dos/int21.asm`, `arch/io.rs`,
  `arch/cpu.rs`, `arch/idt.rs` (`lidt`), `drivers/fb.rs` (MMIO),
  `drivers/ata.rs` (PIO), `boot.rs` (memoria del cargador) y los puntos de
  acceso a memoria `seg:off` simulada en `dos/int21.rs`. Cada bloque lleva
  comentario de invariantes.
- Prohibido en: parser FAT, lógica de despacho DOS (salvo el acceso volátil a
  los buffers de usuario), emulador 8086, `win11-shell`.
- Sin `alloc` en los hitos 1 y 2; los buffers son fijos en pila/estática
  (20 handles, DTA de 128 B, arena MCB de 64 KiB, patrones de búsqueda de
  128 B). Si un hito posterior necesita asignación dinámica se implementará
  un `GlobalAlloc` propio sobre el asignador de marcos (nunca `std`).

## 3. Capa 2: `win11-shell`

### 3.1 Estado actual (sin cambios desde el Hito 1)
- Crate biblioteca `#![no_std]`, sin dependencias.
- `color.rs`: `Color` (0x00RRGGBB) y `PixelFormat` (posiciones/tamaños de
  máscara R/G/B, `encode()`), usado ya por el framebuffer del kernel.
- `geom.rs`: `Point`, `Size`, `Rect` (contains/intersects/intersection) para
  el futuro compositor.
- `theme.rs`: paleta oscura tipo Windows 11 (Mica, superficies, acento
  `#60CDFF`, rojo de cierre, radios de esquina 8/12 px).

### 3.2 Diseño previsto para Hito 3 (compositor y shell)
- **Superficie**: `Canvas` sobre el LFB con `width/height/stride`,
  operaciones `fill_rect`, `blend_rect`, `rounded_rect` (cobertura por
  distancia al radio, antialiasing por pixel), `shadow` (9-slice precalculado
  o blur rápido), `blur_region` (box blur separable en dos pasadas sobre
  zona sucia, radio pequeño) para simular **Mica/Acrylic**.
- **Compositor**: lista de ventanas ordenada por z-order; cada ventana tiene
  `Rect`, estado (normal/minimizada/maximizada), buffer de contenido o
  redibujado por callback; **dirty rectangles** acumulados por daño
  (título, contenido, cursor, barra de tareas) y fusionados antes de
  componer; el fondo Mica se dibuja una vez y se cachea.
- **Escritorio**: fondo con degradado/“bloom” abstracto generado por código;
  barra de tareas inferior translúcida centrada (iconos de Inicio,
  Explorador, Terminal, Ajustes) y bandeja a la derecha (reloj, estado);
  menú Inicio flotante con esquinas redondeadas, barra de búsqueda,
  aplicaciones ancladas y recomendaciones; ventanas con barra de título
  redondeada, botones minimizar/maximizar/cerrar con hover, borde sutil.
- **Cursor**: mapa de bits 32×32 con hotspot, doble buffer para mover sin
  parpadeo.
- **Entrada**: eventos `MouseMove/MouseButton/Wheel/Key`; hover, foco,
  arrastre de ventanas, clic en Inicio/iconos, redimensionado por bordes.
- **Rendimiento**: con KVM basta software rendering a 1280×720; el
  compositor solo redibuja rectángulos sucios. Opcionalmente SSE2 más
  adelante, sin cambiar la API.

### 3.3 Diseño previsto para Hito 4 (Explorador + Terminal)
- **Explorador**: ventana con barra lateral (unidades/directorios), lista de
  archivos y detalles (nombre, tamaño, atributos, fecha), navegación con
  doble clic, conectado directamente a `fs::fat` (misma API que usará INT 21h).
- **Terminal**: emulador de consola con scrollback, prompt `C:\>` y comandos
  integrados: `DIR`, `CD`, `MD`, `RD`, `COPY`, `DEL`, `TYPE`, `REN`, `CLS`,
  `VER`, `VOL`, `CHKDSK`, `MEM`, `HELP`. Los comandos se implementan sobre el
  despachador `INT 21h`/FAT; los `.COM`/`.EXE` se ejecutan en `dos/emu86.rs`
  con salida redirigida a la consola de la ventana.
- **Integración**: el terminal y el explorador comparten el mismo estado de
  volumen y directorio actual; arrastrar y soltar archivos entre ventanas es
  una extensión natural del compositor.

## 4. Compilación, imagen y pruebas (Fase 3)

- Toolchain local en `/DATOS/msdos/.toolchain` (rustup + `rustc/cargo` +
  target `x86_64-unknown-none`), instalado por `scripts/setup-toolchain.sh`.
- `scripts/env.sh` exporta `CARGO_TARGET_DIR=/DATOS/msdos/target` y añade
  `rust-lld` al `PATH`.
- `scripts/build.sh`:
  1. ensambla `boot/boot.asm` y `dos/int21.asm` con NASM (`elf64`);
  2. compila con Cargo (`--release --offline`) usando `.cargo/config.toml`
     (`linker=rust-lld`, `-Tlinker.ld`, `boot/boot.o`, `dos/int21.o`,
     `--gc-sections`);
  3. crea `build/fat.img` con `mformat`/`mmd`/`mcopy` (FAT32 64 MiB por
     defecto; `FAT_KIND=12|16|32` y `FAT_MB` configurables);
  4. monta `build/rust-dos.iso` con `grub-mkrescue` (GRUB 2, BIOS).
- `scripts/run.sh`: QEMU con KVM si `/dev/kvm` es accesible (si no, TCG),
  `-vga std` (VESA/VBE), disco IDE primario maestro con la imagen FAT, CD-ROM
  con la ISO, ratón/teclado PS/2 por defecto. Modos `--headless` y
  `--screenshot`.
- `scripts/smoke-test.sh`: arranque no interactivo, comprobación de marcadores
  de los hitos 1 y 2 en la salida serie (falla si aparece `[!!]`) y verificación
  opcional de `C:\INT21.TXT` con `mtype`.

Comando QEMU exacto (Hito 1):

```bash
qemu-system-x86_64 -accel kvm -cpu host -m 256 -machine pc \
  -drive file=build/fat.img,format=raw,if=ide,index=0,media=disk \
  -cdrom build/rust-dos.iso -boot d -vga std -no-reboot -serial stdio
```

Si no hay KVM: sustituir `-accel kvm -cpu host` por `-accel tcg,thread=multi`.
Para ventana gráfica: quitar `-display none` (el script `run.sh` lo gestiona
según `DISPLAY`/`WAYLAND_DISPLAY`).

## 5. Roadmap de hitos

| Hito | Contenido | Estado |
|---|---|---|
| **1** | Estructura, `linker.ld`, arranque Multiboot2 → Long Mode, consola LFB + serie, ATA PIO, FAT12/16/32, listado de raíz con LFN, build + QEMU | **Completado y verificado en QEMU/KVM** |
| **2** | `INT 21h` principales en Rust (42 servicios: consola, ficheros, fechas, memoria MCB, vectores), FAT con handles y escritura básica, PSP, IDT con `int 0x21` real | **Completado y verificado en QEMU/KVM** → `docs/HITO2.md` |
| **3** | IDT/PIC/PIT, teclado y ratón PS/2, motor 2D + compositor, escritorio Windows 11 (fondo, barra centrada, Inicio, ventanas, cursor) | Planificado |
| **4** | Explorador gráfico sobre FAT, terminal DOS, comandos clásicos y ejecución de `.COM`/`.EXE` vía emulador 8086 | Planificado |
