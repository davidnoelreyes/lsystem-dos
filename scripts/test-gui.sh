#!/usr/bin/env bash
# Prueba gráfica aislada (no modifica smoke-test.sh): arranca GUI y verifica serial.
set -euo pipefail
ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT"

[ -f build/rust-dos.iso ] && [ -f build/fat.img ] || ./scripts/build.sh

if [ "${FORCE_TCG:-0}" = "1" ]; then
  ACCEL=(-accel tcg,thread=multi -cpu max)
elif [ -r /dev/kvm ] && [ -w /dev/kvm ]; then
  ACCEL=(-accel kvm -cpu host)
else
  ACCEL=(-accel tcg,thread=multi -cpu max)
fi

# Store repo server (para App Store selftest)
HTTP_PORT=18081
python3 -m http.server "$HTTP_PORT" --bind 127.0.0.1 --directory store-server/public >/tmp/store-http.log 2>&1 & HTTPSRV=$!
trap 'kill $HTTPSRV 2>/dev/null || true' EXIT

# Pre-cargar paquete de prueba en FAT para fallback de instalacion
mkdir -p /tmp/storetest && cp store-server/public/packages/links2-2.30.zip /tmp/storetest/LINKS2.ZIP
mcopy -o -i build/fat.img /tmp/storetest/LINKS2.ZIP ::/LINKS2.ZIP >/dev/null 2>&1 || true
printf 'http://10.0.2.2:18081/catalog.json\n' > /tmp/storetest/STORE.CFG
mcopy -o -i build/fat.img /tmp/storetest/STORE.CFG ::/STORE.CFG >/dev/null 2>&1 || true

LOG=build/serial-gui.log
rm -f "$LOG"
MON_SOCK=/tmp/qemu-gui-monitor.sock
rm -f "$MON_SOCK"
timeout 90 qemu-system-x86_64 "${ACCEL[@]}" -m 256 -machine pc \
  -drive file=build/fat.img,format=raw,if=ide,index=0,media=disk \
  -cdrom build/rust-dos.iso -boot d -vga std -no-reboot \
  -display none -serial "file:$LOG" -monitor unix:"$MON_SOCK",server,nowait \
  -netdev user,id=n0 -device e1000,netdev=n0 \
  >/tmp/qemu-gui.err 2>&1 & QEMU_PID=$!
# wait for GUI markers then send real keys + screendump
for i in $(seq 1 60); do
  if grep -Fq "[GUI] tick=1000" "$LOG" 2>/dev/null; then
    sleep 1
    python3 - <<'PY2'
import socket,sys,time
sock='/tmp/qemu-gui-monitor.sock'
s=None
for _ in range(30):
    try:
        s=socket.socket(socket.AF_UNIX,socket.SOCK_STREAM); s.connect(sock); break
    except Exception:
        time.sleep(0.2)
if s is None:
    sys.exit(0)
time.sleep(1)
# Enviar teclas reales una por comando (QEMU monitor: una tecla por sendkey)
for k in [b'sendkey v',b'sendkey e',b'sendkey r',b'sendkey ret',b'sendkey d',b'sendkey i',b'sendkey r',b'sendkey ret']:
    s.sendall(k+b'\n'); time.sleep(0.35)
time.sleep(4)
try:
    s.sendall(b'screendump /DATOS/msdos/build/ozone-lsystem-desktop.ppm\n'); time.sleep(1)
    s.sendall(b'quit\n'); time.sleep(0.2)
except Exception:
    pass
try: s.close()
except Exception: pass
PY2
    break
  fi
  sleep 1
done
wait $QEMU_PID 2>/dev/null || true
kill $QEMU_PID 2>/dev/null || true
kill $HTTPSRV 2>/dev/null || true

echo "[test-gui] serial: $LOG"
for marker in \
  "HITO 3 escritorio grafico activo" \
  "HITO 3 WM basico" \
  "Interrupciones habilitadas (STI)" \
  "[GUI] RFLAGS=" \
  "[PS2-SC]" \
  "[TERM] CMD: ver" \
  "[OK] Live Keyboard & L-SYSTEM: comando recibido y ejecutado en GUI"; do
  if grep -Fq "$marker" "$LOG"; then
    echo "[ok] $marker"
  else
    echo "[warn] falta marcador: $marker"
  fi
done

if grep -q '^\[!!\]' "$LOG"; then
  echo "[warn] hay comprobaciones [!!]"
  grep '^\[!!\]' "$LOG" || true
fi

if command -v mdir >/dev/null 2>&1 && mdir -i build/fat.img ::/LINKS/LINKS.EXE >/dev/null 2>&1; then
  echo "[ok] LINKS.EXE presente en C:\\LINKS\\LINKS.EXE"
else
  echo "[warn] LINKS.EXE no presente en build/fat.img"
fi
if [ -f /DATOS/msdos/build/ozone-lsystem-desktop.ppm ]; then
  echo "[ok] screendump guardado: /DATOS/msdos/build/ozone-lsystem-desktop.ppm"
  file /DATOS/msdos/build/ozone-lsystem-desktop.ppm | head -1 || true
  echo "[OK] Captura visual /DATOS/msdos/build/ozone-lsystem-desktop.ppm generada"
else
  echo "[warn] no se generó screendump"
fi

echo "[test-gui] finalizado"
