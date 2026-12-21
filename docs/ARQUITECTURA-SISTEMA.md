# Arquitectura del sistema (rust-dos-kernel)

## Visión
Proyecto **100% Rust** (`no_std`/`no_main` en kernel) inspirado en FreeDOS (FDOS/kernel + FreeCOM), con dos capas:
- **Capa 1 (kernel/servicios DOS)**: arranque, drivers básicos, FAT, INT 21h, emu8086.
- **Capa 2 (UI/Win11 shell)**: compositor gráfico, escritorio, explorador, terminal.

> Estado real: prototipo funcional en QEMU (x86_64). No es una integración binaria completa de todos los repos FDOS ni un clon idéntico de Windows 11.

## Diagrama (bloques)

```text
+-----------------------------------------------------------------------------------+
|                           QEMU / HW x86 PC (BIOS/UEFI GOP)                        |
|  VGA/VESA LFB  |  PS/2 kbd/mouse  |  PIC/PIT  |  ATA PIO  |  (USB futuro: UHCI/EHCI/xHCI) |
+--------+-------+---------+---------+-----+-----+-----+-----+-----------------------+
         |                 |               |           |
         v                 v               v           v
+------------------+ +-----------+   +-----------+ +-------------------+
| drivers/fb       | | drivers/  |   | arch/     | | drivers/ata       |
| VESA/GOP LFB     | | ps2       |   | pic/pit/  | | PIO LBA28 R/W     |
+---------+--------+ +-----+-----+   | idt/isr   | +---------+---------+
          |                |         +-----+-----+           |
          v                v               v                 v
+-----------------------------------------------------------------------------------+
|                              rust-dos-kernel (no_std)                             |
|  console.rs (serial+fb)  |  fs/fat.rs + fs/ntfs.rs (RO)  |  dos/int21.rs (API DOS) |
|  dos/emu86.rs (.COM/.EXE MZ base) | dos/regs.rs | arch/* | mem/mcb | boot/*        |
+------------------------------+----------------------------+-----------------------+
                               |                            |
                               v                            v
+-------------------------------+    +-----------------------------------------------+
| win11-shell (UI en kernel)    |    | Futuro USB (diseño)                            |
| ui/mod.rs compositor WM       |    | FDUSB.SYS/TSR: HCD(PCI) -> USBD -> HID/MSD     |
| escritorio/barra/menú/ventanas|    | USBGuard: allow/block por VID:PID/class        |
| explorador FAT (real)         |    | Toasts en escritorio al conectar/bloquear      |
| terminal DOS (comandos)       |    +-----------------------------------------------+
+-------------------------------+
```

## Mapeo con fuentes FDOS pedidas
- `FDOS/kernel`: referencia para INT 21h, FAT, estructuras DOS (MCB/PSP/DTA). Implementación propia en Rust (`src/dos/*`, `src/fs/fat.rs`).
- `FDOS/freecom`: referencia para comandos shell. Implementado en terminal gráfica (`src/ui/mod.rs`).
- `FDOS/sys/fdisk/format/...`: no integrados como binarios externos; funciones parciales equivalentes en kernel/UI (formateo/particionado real pendiente).
- `FDOS/devload`: no implementado (carga dinámica de drivers DOS pendiente).

## USB (estado)
- **Implementado ahora**: solo entrada PS/2 (teclado/ratón) para escritorio.
- **Diseño previsto**: capa HCD (UHCI/OHCI/EHCI/xHCI) + USBD + HID (kbd/mouse) + Mass Storage BOT + montaje FAT.
- **Seguridad prevista**: parser `C:\FDOS\USBGUARD.CNF` (allow/block VID:PID, class) + notificaciones toast.

## GUI / Explorador
- Escritorio estilo Windows 11 (no idéntico): barra centrada, menú inicio, ventanas con foco/drag/cerrar, reloj PIT.
- Explorador FAT real: navegación cwd, abrir carpetas, ver/abrir `.TXT`, ejecutar `.COM/.EXE`, copiar/renombrar/eliminar/mkdir desde terminal; acciones GUI básicas.
- Inspiración RustyFiles: pestañas/doble panel/preview/archivos comprimidos quedan como siguientes incrementos (ver TODO).

## Memoria (objetivo)
- Todo el código del proyecto en **Rust** (`no_std` donde aplica) + ASM mínimo de arranque/ISR.
- 32/64-bit: kernel/UI en long mode (x86_64 verificado) y scaffolding i686; emu8086 para apps DOS.
- Drivers/USB futuros: también en Rust (traits HAL + módulos HCD/USBD/HID/MSD).
