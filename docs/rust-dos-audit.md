# Auditoría: dividebysandwich/rust-dos vs L-SYSTEM DOS

Fecha: 2026-12-24
Referencia analizada: `https://github.com/dividebysandwich/rust-dos` (commit auditado por clon superficial en `/tmp/rust-dos-ref`, GPL-2.0).

## 1) Estructura de rust-dos (relevante)

- CPU 386/486+: `src/cpu/` (`mod.rs`, `state.rs`, `regs.rs`, `seg.rs`, `mem.rs`, `paging.rs`, `task.rs`, `fault.rs`, `alu.rs`, `farxfer.rs`).
- Decodificación/ejecución: `src/instructions/` (`arith.rs`, `control.rs`, `logic.rs`, `string.rs`, `transfer.rs`, `system.rs`, `operand.rs`, `mmx.rs`, `three_dnow.rs`) + `src/f80.rs` (x87) + `iced-x86` como decoder.
- DPMI: `src/dpmi/` (`int31.rs`, `realcall.rs`, `dos.rs`, `mouse.rs`, `video.rs`, `vm.rs`, `mod.rs`).
- Memoria/DOS: `src/xms.rs`, `src/ems.rs`, `src/mcb.rs`, `src/dos_*`, `src/exec.rs`.
- HW/dispositivos: `src/bus/` (vga/lfb/et4000/mach64/ide/fdc/... ), `src/pic.rs`, `src/timer.rs`, `src/keyboard.rs`, `src/mouse.rs`, `src/audio.rs`, `crates/soundblaster/`, `crates/nuked-opl3/`, `crates/opl/`.
- Modelo de ejecución: emulador de usuario completo (`std`), con `Bus` central, SDL/audio/host, shell propia, no `no_std`.

## 2) Estado actual de L-SYSTEM DOS (commit de trabajo)

- Emulador DOS actual: `rust-dos-kernel/src/dos/emu86.rs` (intérprete 8086 real-mode, registros 16-bit, memoria 1MB, INT 21h/10h/13h/33h/etc.).
- DPMI/PM piezas: `rust-dos-kernel/src/dos/djgpp_pm/` (`int31.rs`, `ldt.rs`, `dpmi_mem.rs`, `irq_reflect.rs`, ...).
- GUI/shell: `rust-dos-kernel/src/ui/desktop_runtime.rs` lanza imágenes DOS vía `emu86::start_image`.
- Store instala paquetes reales en FAT (`C:\APPS\...`) y crea accesos directos.
- Limitación confirmada: Heretic/Doom2 son DOS4GW/386 (LE/DPMI, modo protegido) y fallan en emu86 por prefijos/instrucciones 386 (`0x66/0x67`).

## 3) Gap real para ejecutar Heretic/Doom2

1. **CPU 386+**: ampliar `emu86` (o nuevo core) a registros 32-bit, prefijos 66/67, SIB, tabla 0F, EFLAGS 32-bit, modo protegido (anillos/segmentos), excepciones.
2. **Memoria lineal/protegida**: modelo lineal >=16MB, GDT/LDT reales, traducción de selector:offset a lineal, páginas (opcional según ruta).
3. **DPMI completo para DOS4GW**: INT 2Fh AX=1687h, transición a PM, INT 31h 0000-000C/0100/0200-0205/0300-0305/0501-0503/0600-0604/0800/0900 etc., callbacks/reflect.
4. **Cargador DOS extender/LE**: cargar MZ+stub DOS4GW o payload LE y respetar su flujo de entrada a PM.
5. **Dispositivos/timers**: PIT IRQ0/INT1Ch a 35/70/140Hz estable, teclado IRQ1, ratón INT33h, VGA modo 13h/ModeX/VBE mapeado al framebuffer L-SYSTEM.
6. **Integración no_std**: rust-dos depende de `std`/`Bus`/SDL/host; no es enchufable directo en el kernel bare-metal. Requiere extracción de núcleo CPU+DPMI+memoria a crate `no_std` + adaptador de memoria/IO/interrupciones de L-SYSTEM.

## 4) Riesgo/alcance

- Portar rust-dos completo al kernel no es un cambio seguro de una sola fase. La ruta realista es: (a) núcleo CPU 386+ `no_std` propio o extraído, (b) DPMI host mínimo para DOS4GW, (c) loader LE/stub, (d) VGA/timer/input/audio.
- No se copió código GPL de rust-dos a este árbol en esta fase; solo auditoría. Antes de copiar/adaptar código: mantener cabeceras GPL-2.0 y cumplir licencia.

## 5) Próximo paso técnico recomendado

Implementar en `emu86` (o nuevo `cpu386`) una base 386 verificable:
- registros 32-bit + prefijos 66/67 + SIB + 0F básico,
- pruebas unitarias/trace contra secuencias reales del stub DOS4GW de Heretic,
- luego INT 31h/2Fh 1687h y carga LE.
