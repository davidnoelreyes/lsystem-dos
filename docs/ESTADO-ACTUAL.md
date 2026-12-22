# Estado actual del proyecto

Fecha de verificación: 2026-12-18 (smoke test OK).

## Verificado (smoke-test.sh)
- Hito 1: boot Multiboot2/GRUB, VBE 1280x720x32, ATA PIO, FAT32 montado, raíz listada.
- Hito 2: INT 21h real (30h,2Ch,4Eh,3Dh/3Fh,3Ch/40h/3Fh,39h/3Bh,48h/4Ah/49h,25h/35h,36h), `C:\INT21.TXT` creado y leído.
- Hito 3 base: PIC remapeado, PIT 100 Hz, PS/2 teclado+ratón (IRQ1/IRQ12), STI, escritorio gráfico activo, WM básico (ventanas/drag/foco/inicio/explorador FAT).
- Hito 4 base: emulador 8086 ejecuta `.COM` (INT 21h AH=09h/4Ch); se crea `C:\EMU86.COM` en smoke.
- Hito 4 ampliado: `.COM`/`.EXE` reales desde escritorio/Explorer/Terminal (apps `HELLO.COM`, `VERDOS.COM`, `CAT.COM`, `MZDEMO.EXE` ensambladas con nasm); INT 10h de texto, IVT emulada, PSP, ADC/SBB, MUL/DIV/IMUL/IDIV, LES/LDS, PUSHA/POPA, etc.
- NTFS (extra): detección + listado raíz (solo lectura) verificado con imagen NTFS de prueba.

## Pendiente / siguiente incremento recomendado
- Hito 3 pulido: integración HID USB real (UHCI) además de PS/2, toasts USBGuard, mejor reloj/UI.
- Hito 4: mayor compatibilidad emu8086 (más opcodes/INTs), carga/ejecución `.EXE` MZ más completa, más programas DOS de prueba.
- Explorador: operaciones GUI completas (copiar/renombrar/eliminar/mkdir desde UI), preview, doble panel/pestañas.
- Terminal: más comandos y mejor compatibilidad con sintaxis DOS.
- FS: escritura NTFS no objetivo; mejorar robustez FAT y caché.
- 32-bit: completar ruta i686 (requiere target instalado y pruebas).

## Notas
- Los marcadores de serial usados por `scripts/smoke-test.sh` son parte del contrato de verificación; no cambiarlos sin actualizar el smoke test.
- Entrada real actual: PS/2. USB está en scaffolding (PCI/UHCI/política).

## Mejoras autónomas aplicadas (sesión actual)
- README actualizado al estado real.
- RTC CMOS driver (`drivers/rtc.rs`) + integración en DOS (fecha/hora real) y reloj GUI.
- Altavoz PC (`drivers/speaker.rs`) + comando `BEEP` real.
- NTFS global: volumen NTFS queda montado para uso posterior (además de la sonda de arranque).
- Comandos nuevos en terminal GUI: `NTINFO`, `NTLS`/`DIRNTFS`, `NTCAT`/`NTREAD`, `PCI`/`LSUSB`, `SYSINFO`/`INFO`/`DRIVERS`.
- `TIME`/`DATE` muestran hora/fecha real del RTC.
- About/Help actualizados.
- Fix: RTC se aplica después del selftest de Hito 2 para no romper el contrato de smoke.
- Smoke test: pasa tras los cambios.

## DPMI/XMS/VCPI/COFF (fase incremental, real)
- Integrado en kernel (compila + smoke OK):
  - `memory_xms.rs` / `mem/xms.rs`: A20 (0x92 + 8042), memoria desde Multiboot, XMS base (00/08/09/0A/0C/0D).
  - `paging_gdt.rs` / `arch/paging.rs`: GDT + TSS32 + paginación identidad 16MB (PD/PT0..PT3).
  - `vcpi.rs` / `dos/vcpi.rs`: INT 67h AH=DEh (DE00/01/03/04/05/0C) base.
  - `dpmi_host.rs` / `dos/dpmi.rs`: 2Fh 1687, INT 31h (0000-000D,0100-0102,0200-0205,0300-0304,0400/0401,0500-0503,0600/0601/0604,0800/0801,0A00), tabla LDT, bloques memoria, vectores RM/PM/excepciones.
  - `emu86.rs`: 2Fh XMS/DPMI, 67h VCPI, 31h delegado; 0300h simula INT real usando `DPMI_REGS` en ES:DI; 0500h rellena memoria libre.
  - `coff_loader.rs` / `dos/coff_loader.rs`: parser MZ+COFF+AOUT, 32 secciones, carga+relocs i386 (REL32/DIR32), `Go32InfoBlock`.
  - `ui/mod.rs`: detección DJGPP/go32/CWSDPMI, muestra COFF/entry/relocs/tamaños/go32_info.
  - `docs/tests/dpmi_hello.c`: prueba DJGPP (`__dpmi_int`, `__dpmi_physical_address_mapping`).

### Bloqueador real restante para ejecutar `links-2.30.exe`
- `links-2.30.exe` es DJGPP go32/COFF DPMI 32-bit (7.1MB), no 16-bit real-mode.
- Falta: transición PM Ring3/V86 real, salto a entry COFF, thunks/callbacks RM<->PM ejecutables completos, reflexión IRQ/excepciones 02xx completa, carga completa del binario grande + entorno go32 (transfer buffer <1MB, argv/envp) y paginación por cliente.
- Por eso no se declara “cualquier app 16/32/64-bit soportada”.
