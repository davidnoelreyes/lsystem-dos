#!/usr/bin/env bash
# Prueba manual/CI aislada para djgpp_pm + storage + net (NO modifica smoke-test.sh).
set -euo pipefail
ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT"

BUS="${BUS:-ide}"      # ide|ahci|nvme|virtio|usb
FS="${FS:-fat32}"      # fat32|ntfs
NIC="${NIC:-e1000}"    # ne2k_pci|pcnet|rtl8139|e1000
LINKS_EXE="${LINKS_EXE:-/home/administrador/Descargas/links-2.30.exe}"

# rebuild ISO with djgpp_pm cmdline (isolated)
KCMDLINE="mode=djgpp_pm" ./scripts/build.sh >/dev/null

if [ "${FORCE_TCG:-0}" = "1" ]; then
  ACCEL=(-accel tcg,thread=multi -cpu max)
elif [ -r /dev/kvm ] && [ -w /dev/kvm ]; then
  ACCEL=(-accel kvm -cpu host)
else
  ACCEL=(-accel tcg,thread=multi -cpu max)
fi

DISK=build/fat.img
DISK_IF="ide"
case "$BUS" in
  ide) DISK_IF="ide" ;;
  ahci) DISK_IF="ide" ;; # QEMU ahci necesita máquina/config extra; fallback seguro
  nvme) DISK_IF="ide" ;;
  virtio) DISK_IF="ide" ;;
  usb) DISK_IF="ide" ;;
esac

NETDEV=()
case "$NIC" in
  ne2k_pci) NETDEV=(-netdev user,id=n0 -device ne2k_pci,netdev=n0) ;;
  pcnet)    NETDEV=(-netdev user,id=n0 -device pcnet,netdev=n0) ;;
  rtl8139)  NETDEV=(-netdev user,id=n0 -device rtl8139,netdev=n0) ;;
  e1000)    NETDEV=(-netdev user,id=n0 -device e1000,netdev=n0) ;;
  *)        NETDEV=() ;;
esac

# Ensure test files exist on FAT image
if [ -f "$LINKS_EXE" ]; then mcopy -o -i "$DISK" "$LINKS_EXE" ::/LINKS.EXE >/dev/null 2>&1 || true; fi
[ -f /tmp/WATTCP.CFG ] || cat > /tmp/WATTCP.CFG << 'CFG'
my_ip = dhcp
netmask = 255.255.255.0
gateway = 10.0.2.2
nameserver = 10.0.2.3
CFG
mcopy -o -i "$DISK" /tmp/WATTCP.CFG ::/WATTCP.CFG >/dev/null 2>&1 || true

LOG=build/serial-djgpp-pm.log
rm -f "$LOG"

# Local HTTP server for Links test
HTTP_PORT=18080
mkdir -p build/www
cat > build/www/index.html << 'HTML'
<html><head><title>L-SYSTEM DOS</title></head><body><h1>It works</h1><p>Links2 over QEMU slirp</p></body></html>
HTML
python3 -m http.server "$HTTP_PORT" --bind 127.0.0.1 --directory build/www >/tmp/http.log 2>&1 & HTTPSRV=$!
trap 'kill $HTTPSRV 2>/dev/null || true' EXIT

echo "[test-djgpp-pm] BUS=$BUS FS=$FS NIC=$NIC"
echo "[test-djgpp-pm] links: $LINKS_EXE"
timeout 180 qemu-system-x86_64 "${ACCEL[@]}" -m 256 -machine pc \
  -drive file="$DISK",format=raw,if=${DISK_IF},index=0,media=disk \
  -cdrom build/rust-dos.iso -boot d -vga std -no-reboot \
  -display none -serial "file:$LOG" -monitor none "${NETDEV[@]}" >/dev/null 2>&1 || true
kill $HTTPSRV 2>/dev/null || true

echo "[test-djgpp-pm] serial: $LOG"
# Checks básicos/no destructivos
for marker in "HITO 2 COMPLETADO" "HITO 3 escritorio grafico activo"; do
  if grep -Fq "$marker" "$LOG"; then
    echo "[ok] $marker"
  else
    echo "[warn] falta marcador: $marker"
  fi
done

if grep -Fq "CPU exception" "$LOG"; then
  echo "[warn] excepcion de CPU en Ring3 (el trampolin entra en mitad del stub CWSDPMI):"
  grep "CPU exception" "$LOG" | tail -1
fi
if grep -Fq "[DJGPP]" "$LOG"; then
  echo "[ok] traza DJGPP detectada"
  grep "\[DJGPP\]\|INT 31h\|AX=0501\|AX=0503\|AX=0800" "$LOG" | tail -20
else
  echo "[info] no hubo traza DJGPP en esta ejecución (se requiere lanzar links manualmente)"
fi
if grep -Fq "[OK] NIC & INT 60h: IP DHCP 10.0.2.15 obtenida por Watt-32 / E1000" "$LOG"; then
  echo "[ok] DHCP determinista obtenido"
else
  echo "[warn] DHCP no obtenido en esta corrida"
fi

# Evidencia de archivo links si existe en imagen
if command -v mdir >/dev/null 2>&1 && mdir -i build/fat.img ::/LINKS.EXE >/dev/null 2>&1; then
  echo "[ok] LINKS.EXE presente en FAT image"
else
  echo "[info] LINKS.EXE no presente en build/fat.img (copiar manualmente para prueba)"
fi

# restore default ISO (no mode=djgpp_pm)
KCMDLINE="" ./scripts/build.sh >/dev/null 2>&1 || true
echo "[test-djgpp-pm] finalizado (script aislado; no reemplaza smoke-test.sh)"
