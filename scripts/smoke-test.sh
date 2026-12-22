#!/usr/bin/env bash
# Prueba de humo no interactiva: arranca la ISO en QEMU (KVM si esta
# disponible), captura la salida de COM1 y verifica los hitos 1 y 2.
set -euo pipefail
ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT"

[ -f build/rust-dos.iso ] && [ -f build/fat.img ] || ./scripts/build.sh

if [ "${FORCE_TCG:-0}" = "1" ]; then
    ACCEL=(-accel tcg,thread=multi)
elif [ -r /dev/kvm ] && [ -w /dev/kvm ]; then
    ACCEL=(-accel kvm -cpu host)
else
    ACCEL=(-accel tcg,thread=multi)
fi

LOG=build/serial-smoke.log
rm -f "$LOG"
timeout 60 qemu-system-x86_64 "${ACCEL[@]}" -m 256 -machine pc \
    -drive file=build/fat.img,format=raw,if=ide,index=0,media=disk \
    -cdrom build/rust-dos.iso -boot d -vga std -no-reboot \
    -display none -serial "file:$LOG" -monitor none >/dev/null 2>&1 || true

for marker in \
    "Multiboot2 validado" \
    "Framebuffer VESA/VBE: 1280x720x32" \
    "ATA primario maestro" \
    "Volumen FAT montado: FAT" \
    "Directorio raiz leido:" \
    "HITO 2  ::  SUBSISTEMA INT 21h EN RUST" \
    "INT 21h real (int 0x21): AH=30h" \
    "INT 21h real: AH=2Ch" \
    "INT 21h/4Eh: findfirst" \
    "INT 21h/3Dh+3Fh: apertura y lectura" \
    "INT 21h/3Ch+40h+3Fh: C:\\INT21.TXT creado" \
    "INT 21h/39h+3Bh: mkdir" \
    "INT 21h/48h+4Ah+49h: MCB" \
    "INT 21h/25h+35h: tabla de vectores" \
    "INT 21h/36h: geometria" \
    "HITO 2 COMPLETADO" \
    "HITO 3  ::  PIC/PIT + PS/2 + ESCRITORIO WINDOWS 11" \
    "PIC remapeado a 0x40/0x48" \
    "PIT canal 0 a 100 Hz activo" \
    "PS/2 teclado+raton inicializados" \
    "Interrupciones habilitadas (STI)" \
    "HITO 3 INICIADO" \
    "HITO 3 escritorio grafico activo" \
    "HITO 3 WM basico" \
    "HITO 4 base: emulador 8086 ejecuta .COM"; do
    if ! grep -Fq "$marker" "$LOG"; then
        echo "[smoke] FALLO: no se encontro '$marker' en $LOG" >&2
        echo "----- salida serie -----" >&2
        cat "$LOG" >&2 || true
        exit 1
    fi
done

if grep -q '^\[!!\]' "$LOG"; then
    echo "[smoke] FALLO: hay comprobaciones [!!] en $LOG" >&2
    grep '^\[!!\]' "$LOG" >&2
    exit 1
fi

echo "[smoke] OK: arranque, framebuffer, ATA, FAT, INT 21h, MCB y Hito 3 verificados."
grep -E "Volumen FAT montado|Directorio raiz leido|HITO 2 COMPLETADO|HITO 3 INICIADO" "$LOG" || true

# Comprobacion adicional: el fichero creado desde el kernel debe existir en
# la imagen FAT con el contenido escrito via INT 21h/40h.
if command -v mtype >/dev/null 2>&1; then
    if ! mtype -i build/fat.img ::/INT21.TXT 2>/dev/null | grep -q "implementado en Rust"; then
        echo "[smoke] FALLO: C:\\INT21.TXT no contiene el texto escrito por INT 21h/40h" >&2
        exit 1
    fi
    echo "[smoke] OK: C:\\INT21.TXT contiene el texto escrito desde el kernel."
    if mdir -i build/fat.img ::/HELLO.COM >/dev/null 2>&1; then
        echo "[smoke] OK: C:\\HELLO.COM creado desde el kernel (demo emu8086)."
    fi
fi

# Smoke NTFS: arranca con una imagen NTFS minima y verifica deteccion.
python3 scripts/make-ntfs-test-image.py build/ntfs.img >/dev/null
LOG_NTFS=build/serial-ntfs-smoke.log
rm -f "$LOG_NTFS"
timeout 60 qemu-system-x86_64 "${ACCEL[@]}" -m 256 -machine pc \
    -drive file=build/ntfs.img,format=raw,if=ide,index=0,media=disk \
    -cdrom build/rust-dos.iso -boot d -vga std -no-reboot \
    -display none -serial "file:$LOG_NTFS" -monitor none >/dev/null 2>&1 || true
for marker in \
    "NTFS detectado:" \
    "HOLA.TXT" \
    "LEEME.TXT" \
    "NTFS root entries (MFT scan):"; do
    if ! grep -Fq "$marker" "$LOG_NTFS"; then
        echo "[smoke] FALLO NTFS: no se encontro el marcador: $marker" >&2
        tail -n 40 "$LOG_NTFS" >&2 || true
        exit 1
    fi
done
echo "[smoke] OK: NTFS detectado y raiz listada (HOLA.TXT, LEEME.TXT)."

