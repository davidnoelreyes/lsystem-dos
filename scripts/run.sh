#!/usr/bin/env bash
# Arranca rust-dos-kernel (Hito 1) en QEMU con KVM (si /dev/kvm es accesible)
# y pantalla VGA estandar con framebuffer VESA/VBE solicitado por GRUB.
#
# Uso:
#   ./scripts/run.sh                 # ventana grafica si hay DISPLAY; si no, headless
#   ./scripts/run.sh --headless      # sin ventana; consola serie por stdout
#   ./scripts/run.sh --screenshot F  # headless, guarda una captura PPM en F y sale
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT"

[ -f build/rust-dos.iso ] || { echo "Falta build/rust-dos.iso. Ejecuta ./scripts/build.sh"; exit 1; }
[ -f build/fat.img ] || { echo "Falta build/fat.img. Ejecuta ./scripts/build.sh"; exit 1; }

MODE="auto"
SHOT=""
SERIAL_FILE="build/serial.log"
case "${1:-}" in
    --headless) MODE="headless" ;;
    --screenshot)
        MODE="screenshot"
        SHOT="${2:?uso: run.sh --screenshot salida.ppm}"
        ;;
esac

if [ -r /dev/kvm ] && [ -w /dev/kvm ]; then
    ACCEL=(-accel kvm -cpu host)
else
    echo "[run] /dev/kvm no accesible: usando TCG (mas lento)." >&2
    ACCEL=(-accel tcg,thread=multi)
fi

COMMON=(
    -m 256
    -machine pc
    -drive file=build/fat.img,format=raw,if=ide,index=0,media=disk
    -cdrom build/rust-dos.iso
    -boot d
    -vga std
    -no-reboot
)

if [ "$MODE" = "auto" ] && { [ -n "${DISPLAY:-}" ] || [ -n "${WAYLAND_DISPLAY:-}" ]; }; then
    # Ventana grafica + log serie en fichero
    exec qemu-system-x86_64 "${ACCEL[@]}" "${COMMON[@]}" \
        -serial "file:$SERIAL_FILE" \
        -monitor none
fi

if [ "$MODE" = "screenshot" ]; then
    MON_SOCK="/tmp/opencode/qemu-mon-$$.sock"
    rm -f "$MON_SOCK"
    qemu-system-x86_64 "${ACCEL[@]}" "${COMMON[@]}" \
        -display none \
        -serial "file:$SERIAL_FILE" \
        -monitor "unix:$MON_SOCK,server,nowait" &
    QPID=$!
    cleanup() { kill "$QPID" 2>/dev/null || true; wait "$QPID" 2>/dev/null || true; rm -f "$MON_SOCK"; }
    trap cleanup EXIT
    sleep 5
    python3 - "$MON_SOCK" "$SHOT" <<'PY'
import socket, sys, time
sock_path, shot = sys.argv[1], sys.argv[2]
s = socket.socket(socket.AF_UNIX, socket.SOCK_STREAM)
s.connect(sock_path)
time.sleep(0.3)
s.sendall(f"screendump {shot}\n".encode())
time.sleep(1.0)
s.close()
PY
    # Esperar a que QEMU termine de escribir el PPM
    for _ in 1 2 3 4 5 6 7 8 9 10; do [ -s "$SHOT" ] && break; sleep 0.3; done
    echo "[run] Captura guardada en $SHOT ($(stat -c%s "$SHOT" 2>/dev/null || echo 0) bytes)"
    exit 0
fi

# Headless: serie por stdout (sin monitor interactivo)
exec qemu-system-x86_64 "${ACCEL[@]}" "${COMMON[@]}" \
    -display none \
    -serial stdio \
    -monitor none
