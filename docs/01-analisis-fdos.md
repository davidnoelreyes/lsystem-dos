# Análisis del repositorio oficial `FDOS/kernel` (Fase 1)

> Fuente analizada: `https://github.com/FDOS/kernel`, rama `master`
> (descargada en `/DATOS/msdos/fdos-kernel.tar.gz` y extraída en
> `/DATOS/msdos/fdos-kernel-src`). Licencia **GPL v2**; el README del proyecto
> indica que procede de DOS-C (Pat Villani) y que la versión 0xFD actual es la
> 2.45 (2045).

## 1. Inventario del repositorio

Recuento de ficheros por directorio (sin contar subdirectorios):

| Directorio | Ficheros | Contenido principal |
|---|---:|---|
| `boot/` | 5 | Sectores de arranque: `boot.asm` (FAT12/16, 593 líneas), `boot32.asm` (FAT32, 413), `boot32lb.asm` (FAT32 con aritmética de 32 bits / LBA, 428), `oemboot.asm` (677), `magic.mac` (desplazamientos compartidos) |
| `sys/` | 4 | `sys.c` (utilidad `SYS` v3.6f que instala boot sector + `KERNEL.SYS`), `bin2c.c`, `fdkrncfg.c`, `talloc.c` |
| `kernel/` | 70 | Núcleo C y ensamblador: FAT, MCB, tareas/EXEC, INT 21h/2Fh, consola, teclado, disco, reloj, NLS… |
| `drivers/` | 4 | `floppy.asm` (controladora de disquete), `rdpcclk.asm`, `wratclk.asm`, `wrpcclk.asm` (reloj PC) |
| `hdr/` | 33 | Cabeceras: `portab.h`, `fat.h`, `mcb.h`, `device.h`, `dsk.h`, `pcb.h`, `process.h`, `sft.h`, `dirmatch.h`, `exe.h`, `kconfig.h`, `version.h`… |
| `bin/`, `docs/`, `test/`, `tests/`, `utils/`, `share/`, `setver/` | — | Scripts de arranque, pruebas, utilidades y documentación del proyecto |

Ficheros clave estudiados en detalle (líneas):

| Fichero | Líneas | Papel |
|---|---:|---|
| `kernel/inthndlr.c` | 3429 | Despacho de llamadas al sistema `INT 21h`, `INT 2Fh` y servicios internos |
| `kernel/fatfs.c` | 1951 | Operaciones de fichero sobre FAT: abrir, cerrar, borrar, renombrar, mkdir/rmdir, extensión de cadenas |
| `kernel/fatdir.c` | 478 | Directorios: `dir_open`, `dir_read`, `dos_findfirst`/`dos_findnext`, conversión 8.3 |
| `kernel/task.c` | 922 | PSP, entorno, carga de `.COM` y `.EXE`, `DosExec` (EXEC), vectores |
| `kernel/memmgr.c` | 506 | Gestor de bloques MCB (`DosMemAlloc/Free/Change/Largest/Check`, `FreeProcessMem`, `joinMCBs`) |
| `kernel/main.c` | 783 | `FreeDOSmain`, `init_kernel`, `PSPInit`, `setup_int_vectors`, configuración |
| `kernel/fattab.c` | — | Acceso a la tabla FAT: `getFATblock`, `next_cluster`, `is_free_cluster`, `read_fsinfo`, `write_fsinfo` |
| `kernel/dsk.c`, `kernel/initdisk.c` | — | Capa de dispositivo de bloque, DPB, geometrías CHS/LBA, `CalculateFATData` |
| `boot/boot.asm`, `boot32*.asm` | 593 / 413 / 428 | Carga de `KERNEL.SYS` por el sector de arranque |

## 2. Flujo de arranque en FreeDOS

1. **BIOS → sector de arranque (VBR/MBR)**: la BIOS carga los 512 bytes del
   sector de arranque en `0000:7C00` y salta a él (INT 19h). El sector usa
   INT 13h (CHS y, en `boot32lb.asm`, lectura con registros de 32 bits/LBA).
2. **Localización de `KERNEL.SYS`**: el sector de arranque lee el directorio
   raíz y la FAT, busca el fichero del núcleo y sigue su cadena de clusters.
   `boot.asm` (FAT12/16) y `boot32.asm` (FAT32) son variantes de una sola
   etapa; `magic.mac` comparte desplazamientos y permite a `SYS` parchear
   nombre/segmento de carga. El segmento de carga por defecto es `0060h`
   (`0x60:0000`, `DOS_PSP = 0x0060` en `hdr/mcb.h`), con tamaño máximo de
   núcleo de 128 KiB según los comentarios de `boot.asm`.
3. **Instalación**: `sys/sys.c` es la utilidad `SYS` (v3.6f) que escribe el
   sector de arranque adecuado (FAT12/16/32) y copia `KERNEL.SYS`. El núcleo
   puede residir en el área convencional o en HMA según la configuración.
4. **Entrada al núcleo**: `kernel/kernel.asm` arranca con un salto corto sobre
   el área de configuración de bajo nivel (firma `CONFIG`: `ForceLBA`,
   `GlobalEnableLBAsupport`, `PartitionMode` MBR/GPT/híbrido, flags de
   depuración, etc.), recoloca el núcleo y llama a `FreeDOSmain`.
5. **Inicialización (`kernel/main.c`)**: `init_kernel()` ejecuta, entre otros:
   `init_oem()` (RAM en KiB), `MoveKernel`, `InitIO`, `InitPrinters`,
   `InitSerialPorts`, `init_PSPSet(DOS_PSP)`, `set_DTA`, `PSPInit`,
   `Init_clk_driver`, `dsk_init()`, `PreConfig()`, `DoConfig(0/1/2)`
   (CONFIG.SYS en tres pasadas para drivers y `INSTALL=`), `FsConfig()`,
   `PostConfig()`, `setup_int_vectors()` y el bucle `kernel()`.
6. **Servicios residentes**: el núcleo mantiene la tabla de vectores
   (`INT 20h..24h`, `2Fh`, etc.), atiende el reloj/disquetera y expone la API
   DOS a través de `INT 21h`.

## 3. Módulos críticos del núcleo original

### 3.1 Llamadas al sistema — `kernel/inthndlr.c`
- `int21_entry(iregs)` → `int21_handler(...)` es la puerta de entrada desde el
  vector `INT 21h`; `int21_syscall(...)` / `int21_service(...)` atienden
  llamadas internas del propio núcleo. El despacho principal es un `switch`
  sobre `AH`/`AL` (casos 00h–6Ch y extensiones) y otro sobre `AH=33h`, etc.
- `hdr/pcb.h` define `iregs` (registros AX/BX/CX/DX/SI/DI/BP/DS/ES) usado
  como estructura de paso de parámetros entre ensamblador y C.
- `int2F_12_handler` implementa la interfaz `INT 2Fh/12xx` (instalación de
  servicios internos del núcleo).
- La traducción a Rust se plantea como una tabla de despacho `AH → función`
  con un `Regs` equivalente, sin punteros FAR.

### 3.2 Sistema de archivos FAT — `fatfs.c`, `fatdir.c`, `fattab.c`, `initdisk.c`
- `fatdir.c`: `dir_open`, `dir_read`, `dir_write_update`,
  `dos_findfirst`/`dos_findnext`, `ConvertName83ToNameSZ` y
  `ConvertNameSZToName83` (nombres 8.3), `dirmatch.h` para comodines.
- `fatfs.c`: `dos_open`, `dos_close`, `dos_delete`, `dos_rmdir`, `dos_rename`,
  `dos_mkdir`, `clus2phys`, `getdstart`/`setdstart`, `find_fname`,
  `merge_file_changes`, `wipe_out`, `extend`/`extend_dir`, `first_fat`,
  `map_cluster`, `find_fat_free`.
- `fattab.c`: `getFATblock`, `next_cluster`, `is_free_cluster`,
  `read_fsinfo`/`write_fsinfo` (FSInfo de FAT32), `ISFAT32`.
- `initdisk.c` / `dsk.c`: lectura del sector 0, construcción de la DPB
  (`CalculateFATData`), geometrías CHS/LBA (`LBA_Get_Drive_Parameters`),
  tabla de unidades (`ddt`, `getddt`) y operaciones de bloque.
- `hdr/fat.h`: atributos y constantes (`D_RDONLY 0x01`, `D_HIDDEN 0x02`,
  `D_SYSTEM 0x04`, `D_VOLID 0x08`, `D_DIR 0x10`, `D_ARCHIVE 0x20`,
  `D_LFN = 0x0F`, `DELETED`/`EXT_DELETED`, `LONG_LAST_CLUSTER`,
  `LONG_BAD`). Estos valores se han reproducido literalmente en
  `rust-dos-kernel/src/fs/fat.rs`.

### 3.3 Memoria — `kernel/memmgr.c` y `hdr/mcb.h`
- El núcleo original asigna memoria del área convencional mediante una cadena
  de **MCB** (`struct mcb`): `m_type` (`0x4D 'M'` normal, `0x5A 'Z'` último),
  `m_psp` (propietario), `m_size` en párrafos (16 bytes) y `m_name[8]`
  (extensión FreeDOS).
- Estrategias: first-fit, best-fit, last-fit, con variantes altas/bajas
  (`FIRST_FIT`, `BEST_FIT`, `LAST_FIT`, flags `0x40/0x80`).
- API: `DosMemAlloc`, `DosMemFree`, `DosMemChange` (redimensionar),
  `DosMemLargest`, `DosMemCheck`, `FreeProcessMem`, `joinMCBs`, `adjust_far`.

### 3.4 Procesos y ejecución — `kernel/task.c`, `hdr/process.h`, `hdr/pcb.h`
- `psp` (`hdr/process.h`): bloque de 256 bytes en el segmento del programa
  (propietario, vector de salida, handles, DTA, entorno…). `PSPInit` en
  `main.c` crea el PSP del núcleo/COMMAND.COM.
- `new_psp`, `child_psp`, `ChildEnv` construyen el PSP y el bloque de entorno.
- `DosComLoader`: carga binarios `.COM` en `PSP:0x100` (máximo 64 KiB menos
  PSP/pila). `DosExeLoader`: valida cabecera `MZ` (`hdr/exe.h`), aplica
  reubicaciones y carga segmentos. `DosExec` (INT 21h/4Bh): localiza el
  programa, elige cargador por extensión y transfiere el control
  (`load_transfer`); `return_user` restaura al padre.

### 3.5 Consola, dispositivos y cabeceras
- `kernel/chario.c`, `console.asm`, `prf.c`, `serial.asm`, `printer.asm`:
  E/S de caracteres, consola, impresora, formateo.
- `hdr/device.h`: cabecera de driver de dispositivo en modo real
  (`dh_name`, `dh_attr`, `dh_strategy`, `dh_interrupt`), peticiones
  `C_INIT (0x00)` … `C_GENIOCTL (0x13)`, códigos de error `E_*`.
- `drivers/floppy.asm`: acceso de bajo nivel a la FDC; `drivers/*clk.asm`:
  reloj CMOS/RTC. `initclk.c`, `sysclk.c`, `systime.c`: hora/fecha DOS.
- `hdr/dsk.h`, `hdr/buffer.h`, `hdr/sft.h`, `hdr/nls.h`… completan el modelo
  de discos, caché de buffers, tabla de ficheros abiertos (SFT) y NLS.

## 4. Dependencias de hardware del original

| Aspecto | FreeDOS kernel original | Consecuencia para la transición |
|---|---|---|
| CPU | Modo real 16 bits, arranque compatible **8086/8088**. El binario puede compilarse para 8086, 80186 (`I186`) o 80386 (`I386`): `main.c` imprime "80386 CPU required" si se compiló con `I386`. FAT32 (`WITHFAT32`) y `boot32lb.asm` usan aritmética de 32 bits (requieren 386+ en la práctica) | El núcleo Rust usa **x86_64 en modo largo**, sin segmentación ni límite de 1 MiB; la API DOS se emula en software |
| Memoria | Segmentada `seg:off` (64 KiB por segmento), espacio físico de 20 bits (1 MiB, con A20/HMA y UMB vía XMS). Sin protección: cualquier programa escribe cualquier dirección | Memoria lineal plana; el mapa de 4 GiB identifica los primeros 4 GiB con páginas de 2 MiB. La "memoria convencional" DOS será un arena reservada dentro de esa región |
| Interrupciones | IVT en los primeros 1 KiB, PIC 8259, vectores `INT 20h..24h`, `2Fh`, `33h`, BIOS `INT 10h/13h/16h/1Ah` | IDT de 64 bits + PIC remapeada; llamadas BIOS sustituidas por drivers nativos (ATA PIO, PS/2, PIT, framebuffer) |
| Arranque | BIOS INT 19h → VBR de 512 bytes → INT 13h → `KERNEL.SYS` | GRUB2 (Multiboot2) carga un ELF64 y entrega framebuffer VESA/VBE; el stub activa modo largo. GRUB EFI (GOP) usaría la misma etiqueta de framebuffer |
| Disco | INT 13h CHS/LBA, FDC, DPB por unidad | Driver ATA PIO LBA28 (`drivers/ata.rs`, ya operativo en Hito 1); FAT12/16/32 nativo en Rust |
| Entrada/salida | Teclado PS/2/BIOS INT 16h, ratón vía driver de ratón DOS, UART 8250/16550, PIT/RTC | UART 16550 (`arch/serial.rs`), PS/2 8042 y PIT en Hito 3 |
| Vídeo | Texto VGA/BIOS INT 10h; gráficos solo con drivers VESA del usuario | Framebuffer lineal 32 bpp obligatorio (`drivers/fb.rs` + `win11-shell`) |
| Toolchain | C (Watcom C) + NASM/JWASM, objetivo DOS `.SYS`/`.EXE` | Rust `#![no_std]` (`x86_64-unknown-none`) + NASM para el stub; enlazado con `rust-lld` y `linker.ld` |

## 5. Traducción a Rust: correspondencia de módulos

| Original (FDOS/kernel) | Rust (`rust-dos-kernel/`) | Estado |
|---|---|---|
| `boot/boot.asm`, `boot32*.asm`, `kernel/kernel.asm` (entrada) | `boot/boot.asm` (Multiboot2 → Long Mode) + `arch/cpu.rs` | **Hito 1: completo** |
| `kernel/main.c` (init) | `src/main.rs`, `src/boot.rs` (información Multiboot2) | **Hito 1: completo** |
| `kernel/chario.c`, `console.asm`, `serial.asm` | `src/console.rs`, `src/arch/serial.rs`, `src/drivers/fb.rs`, `src/font.rs` | **Hito 1: completo** (consola sobre LFB) |
| `kernel/dsk.c`, `initdisk.c` (capa de bloque) | `src/drivers/ata.rs`, `src/fs/mod.rs` (`BlockDevice`) | **Hito 1: lectura**; caché/escritura después |
| `kernel/fatdir.c` (raíz, 8.3, LFN) | `src/fs/fat.rs` (`for_each_root_entry`, `DirEntry`, `LfnState`) | **Hito 1: completo** |
| `kernel/fattab.c`, `fatfs.c` | `src/fs/fat.rs` (`raw_fat_entry`, `next_cluster`, `cluster_to_lba`); operaciones de fichero en Hito 2 | Parcial (lectura de FAT y cadenas) |
| `kernel/inthndlr.c` (INT 21h/2Fh) | `src/dos/` → `regs.rs`, `int21.rs`, `dispatch.rs` | Hito 2 |
| `kernel/memmgr.c`, `hdr/mcb.h` | `src/mem/` → `mcb.rs`, `pmm.rs` (mapa Multiboot2), `heap.rs` | Hitos 2–3 |
| `kernel/task.c`, `hdr/process.h`, `hdr/exe.h` | `src/task/` → `psp.rs`, `exec.rs`; `src/dos/emu86.rs` (intérprete 8086 para `.COM`/`.EXE`) | Hito 4 |
| `hdr/device.h`, `drivers/*.asm` | `src/drivers/` (`ata.rs`, `fb.rs`, futuros `ps2.rs`, `pit.rs`, `fdc.rs`) | Progresivo |
| `hdr/fat.h` (constantes D_*) | `src/fs/fat.rs` (`ATTR_*`) | **Hito 1: completo** |

## 6. Decisiones de diseño derivadas del análisis

1. **Sin modo V8086 en modo largo**: x86_64 no permite VM86. Para ejecutar
   `.COM`/`.EXE` reales se descarta depender de VM86 y se opta por un
   **intérprete 8086 en Rust** (`dos/emu86.rs`) que expone las interrupciones
   DOS como llamadas al despachador `INT 21h` nativo; los `.COM`/`.EXE`
   sencillos (utilidades de texto, `DIR`, `COPY`, `CHKDSK`) son el objetivo
   del Hito 4. El despachador `INT 21h` (Hito 2) es además la API que usa la
   terminal integrada y el explorador de archivos.
2. **Framebuffer vía Multiboot2**: GRUB ya programa VESA/VBE (BIOS) o GOP
   (UEFI) y entrega dirección, pitch, resolución y máscaras de color en la
   etiqueta tipo 8. El kernel no necesita invocar INT 10h en modo real; pide
   1280×720×32 en su cabecera Multiboot2 y valida el formato al arrancar
   (`PixelFormat` en `win11-shell`). La misma ruta sirve para BIOS y UEFI.
3. **Identidad de los primeros 4 GiB**: simplifica el acceso a la LFB
   (`0xFD000000` en QEMU), a la información Multiboot2 y a las estructuras del
   kernel; los futuros asignadores pueden construir mapeos adicionales.
4. **Aislamiento de `unsafe`**: ensamblador de arranque, puertos de E/S
   (`arch/io.rs`), acceso volátil al LFB, parseo de estructuras del cargador y
   sectores DMA/PIO. La lógica FAT y el futuro despachador DOS son Rust seguro.
5. **Capas desacopladas**: `win11-shell` (crate `#![no_std]`, sin acceso
   directo a puertos) contiene color/geometría/tema y, en hitos siguientes,
   compositor y widgets; `rust-dos-kernel` le entrega un framebuffer y eventos
   de entrada. El kernel no depende de la GUI para arrancar o leer FAT.
