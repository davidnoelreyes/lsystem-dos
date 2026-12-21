# Hito 2 — Subsistema `INT 21h` en Rust sobre FAT y MCB

Estado: **completado y verificado en QEMU/KVM** (`./scripts/build.sh &&
./scripts/smoke-test.sh`). Entregable del hito 2 del plan descrito en
`docs/02-arquitectura-rust.md`.

## 1. Objetivo

Portar a Rust puro (`no_std`, sin `alloc`) la capa de servicios DOS que en
FDOS/kernel vive sobre todo en `kernel/inthndlr.c`, con el soporte de ficheros
de `fatfs.c`/`fatdir.c`/`fattab.c` y la gestión de memoria de `memmgr.c`:

- despacho de `INT 21h` desde una tabla `match AH`, con códigos de error DOS;
- handles de fichero sobre el volumen FAT ya montado en el Hito 1;
- lectura, escritura, creación, truncado, borrado, mkdir/rmdir, chdir,
  findfirst/findnext, atributos y navegación de rutas;
- fecha/hora DOS, tabla de vectores, PSP mínimo y arena MCB;
- una prueba automática que ejecuta `int 0x21` **de verdad** a través de la IDT.

La semántica de servicios y estructuras se tomó de `fdos-kernel-src`
(`inthndlr.c`, `fatfs.c`, `fatdir.c`, `memmgr.c`, `hdr/fat.h`,
`hdr/process.h`, `hdr/version.h`).

## 2. Diseño

### 2.1 IDT y stub assembler

`src/arch/idt.rs` instala una IDT de 256 entradas. Todas las entradas apuntan a
`spurious_stub` (`IRETQ`); el vector `0x21` es una *interrupt gate* de 64 bits
con DPL=3 (`0xEE`) que apunta a `int21_stub` en `dos/int21.asm`.

El stub guarda los registros visibles para DOS en una estructura `Regs` de 88
bytes (misma disposición que `dos::regs::Regs`), sitúa `rdi = rsp`, llama a
`rust_int21_handler(&mut Regs)` y restaura AX/DX/RFLAGS antes de `IRETQ`.
Reserva 104 bytes (88 + 16 de padding) para mantener RSP alineado a 16 según
la ABI SysV.

**No se remapea el PIC**: en este hito IF permanece a 0 y las interrupciones de
hardware siguen deshabilitadas. Si el PIC se hubiera remapeado a `0x20`, IRQ1
(teclado) colisionaría con el vector DOS `0x21`. Las `int 0x21` son
interrupciones por software y funcionan con IF=0.

### 2.2 Registros y punteros

`dos/regs.rs` define `Regs` con `#[repr(C)]` y los accesores de 8/16 bits.
`raw_int21()` ejecuta `int 0x21` real con `inout` de los registros que la ABI
permite; la prueba usa esa vía para los servicios sin punteros (30h, 2Ch).

Los servicios con `DS:DX` se prueban llamando a `dos::dispatch()` directamente
desde Rust: en modo largo no se pueden cargar segmentos reales arbitrarios en
DS. Para que esas pruebas puedan apuntar a memoria del kernel (situada en
`0x100000`), el campo de 64 bits `ds` lleva un bit de marca (`FLAT_PTR_FLAG`);
cuando está puesto, el resto del campo es la dirección lineal completa. Los
punteros real-mode clásicos `(seg << 4) + off` siguen funcionando y son los que
usará el emulador 8086 del Hito 4.

### 2.3 Escritura en FAT

`src/fs/fat.rs` se amplió sin romper la API del Hito 1:

- `write_fs_bytes()` hace lectura-modificación-escritura del sector para no
  pisar bytes vecinos.
- `set_fat_entry()` escribe la entrada en **todas** las copias de la FAT,
  respetando el ancho de FAT12 (12 bits entrelazados), FAT16 y FAT32 (con
  preservación de los 4 bits altos reservados).
- `alloc_cluster()` / `free_chain()` gestionan la cadena con `next_free_hint`
  y un guardián contra bucles.
- `read_file()` / `write_file()` recorren la cadena de clusters y actualizan
  el tamaño y el slot de directorio.
- `create_file()`, `create_dir()` (con `.` y `..`), `delete_entry()`,
  `set_entry_attrs()`, `rename_entry()`, `parent_of()` y
  `count_free_clusters()` completan las operaciones de directorio.
- `normalize_dir()` resuelve un detalle importante: en FAT32 la raíz **no** es
  un área fija de sectores, sino una cadena que empieza en `root_cluster`. El
  recorrido de la raíz del Hito 1 se reescribió para usar esa cadena (antes
  `root_dir_sectors = 0` hacía que no se leyera ninguna entrada en FAT32).
- `count_free_clusters()` lee la FAT sector a sector en lugar de hacer una
  lectura ATA por cluster (de ~129000 lecturas a ~1009).

`src/drivers/ata.rs` añade `write_sector()` (comando ATA `0x30`, WRITE SECTORS
PIO) con sondeo de BSY/DRQ/ERR, y `BlockDevice::write_sector` tiene una
implementación por defecto para dispositivos de solo lectura.

### 2.4 Estado DOS, handles y MCB

`dos/int21.rs` mantiene el estado en estáticos (sin asignador):

- 20 handles (`FileHandle { entry, pos, flags }`), DTA de 128 bytes y estado de
  búsqueda con patrón de 128 bytes;
- fecha/hora DOS y directorio actual (`Option<u32>`, `None` = raíz);
- tabla de 256 vectores y PSP de 256 bytes (`dos/psp.rs`);
- arena MCB de 64 KiB (`dos/mcb.rs`) con first-fit, división, fusión de bloques
  libres, `largest()` para 48h/BX=FFFF, `resize()` y `free()`.

Los códigos de error siguen `hdr/error.h` de FDOS: 01h función inválida, 02h
fichero no encontrado, 03h ruta no encontrada, 05h acceso denegado, 08h memoria
insuficiente, 12h no hay más entradas, 14h unidad inválida.

### 2.5 Servicios implementados

| AH | Servicio | AH | Servicio |
|---|---|---|---|
| 00h / 4Ch | Terminar | 35h | Obtener vector |
| 01h | Lee carácter (devuelve NUL: sin teclado aún) | 36h | Espacio libre en disco |
| 02h | Escribe carácter en DL | 39h | MKDIR |
| 06h | E/S directa consola | 3Ah | RMDIR |
| 09h | Escribe cadena `$` | 3Bh | CHDIR |
| 0Ah | Entrada de línea no bloqueante | 3Ch | Crear/truncar fichero |
| 0Bh / 0Ch | Estado del teclado | 3Dh | Abrir fichero |
| 0Eh | Escribe carácter en AL | 3Eh | Cerrar handle |
| 19h | Unidad actual (C:) | 3Fh | Leer fichero |
| 1Ah | Fijar DTA | 40h | Escribir fichero |
| 21h | Escritura a fichero (sin soporte, OK) | 41h | Borrar fichero |
| 25h | Fijar vector | 42h | LSEEK |
| 2Ah / 2Bh | Obtener / fijar fecha | 43h | Obtener / fijar atributos |
| 2Ch / 2Dh | Obtener / fijar hora | 48h | Asignar memoria |
| 2Fh | Obtener DTA | 49h | Liberar memoria |
| 30h | Versión (devuelve 07.01) | 4Ah | Redimensionar bloque |
| 33h | Ctrl-Break | 4Eh / 4Fh | FINDFIRST / FINDNEXT |
| 54h | Modo de verificación | 55h | Crear PSP |
| 62h | Obtener PSP | | |

## 3. Compilación y ejecución

`scripts/build.sh` ensambla también `dos/int21.asm` y lo pasa a `rust-lld`
mediante `-C link-arg=dos/int21.o` en `.cargo/config.toml`. El resto del flujo
(ISO GRUB + imagen FAT) es idéntico al Hito 1.

```bash
cd /DATOS/msdos
./scripts/build.sh
./scripts/smoke-test.sh
./scripts/run.sh
```

Comando QEMU exacto (sin cambios):

```bash
qemu-system-x86_64 -accel kvm -cpu host -m 256 -machine pc \
  -drive file=build/fat.img,format=raw,if=ide,index=0,media=disk \
  -cdrom build/rust-dos.iso -boot d -vga std -no-reboot -serial stdio
```

## 4. Verificación

La pruebas automática imprime una línea `[OK]` por servicio comprobado:

- `int 0x21` real: AH=30h → AX=0701h, AH=2Ch → CX=0332h (03:50);
- 1Ah fija el DTA; 4Eh encuentra `README.TXT` (239 bytes) y rellena el DTA;
- 3Dh+3Fh abren y leen `README.TXT`; 3Eh cierra el handle;
- 3Ch+40h+3Fh crean `C:\INT21.TXT`, escriben 39 bytes y los vuelven a leer;
- 39h+3Bh crean `C:\INT21DIR` y navegan a raíz (idempotente entre ejecuciones);
- 48h+4Ah+49h comprueban first-fit, resize y free del MCB;
- 25h+35h comprueban el round-trip de un vector;
- 36h comprueba geometría y clusters libres del volumen;
- mensaje final `HITO 2 COMPLETADO`.

`scripts/smoke-test.sh` verifica todos esos marcadores en la salida serie,
falla si aparece algún `[!!]` y, si `mtools` está disponible, comprueba con
`mtype -i build/fat.img ::/INT21.TXT` que el fichero creado desde el kernel
contiene el texto escrito por INT 21h/40h.

Resultado observado en QEMU/KVM: 12 comprobaciones `[OK]`, sin `[!!]`,
`HITO 2 COMPLETADO`, y `mdir` muestra `INT21.TXT` (39 bytes) e `INT21DIR`.

## 5. Limitaciones (por diseño, para los próximos hitos)

- No hay teclado real: 01h/0Ah/0Bh/0Ch devuelven valores vacíos hasta que el
  Hito 3 instale el controlador PS/2 y el PIT.
- No se remapea el PIC ni se habilitan IRQ; IF sigue a 0.
- Handle table fija de 20 entradas; no hay SFT ni duplicación de handles.
- El cargador `.COM`/`.EXE` y el intérprete 8086 (`dos/emu86.rs`) son parte
  del Hito 4; el PSP actual es solo la estructura mínima.
- `rename_entry()` cambia el nombre 8.3 pero no reescribe posibles LFN VFAT.
- La fecha del reloj es fija (17/12/2026, 03:50) hasta que exista el PIT.
- Sin caché de sectores: cada operación FAT hace PIO real (aceptable en QEMU).

## 6. Siguiente hito (3)

IDT/PIC/PIT y controladores PS/2, motor 2D y compositor con Write-Back sobre
el framebuffer ya detectado, y escritorio con estética Windows 11 (fondo Mica,
barra de tareas centrada, menú Inicio, ventanas y cursor).
