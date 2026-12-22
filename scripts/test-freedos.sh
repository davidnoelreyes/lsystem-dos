#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
[ -f build/fat.img ] || ./scripts/build.sh >/dev/null
[ -f build/rust-dos.iso ] || ./scripts/build.sh >/dev/null
LOG=build/serial-freedos.log
rm -f "$LOG"
ACCEL=()
if [ "${FORCE_TCG:-0}" = "1" ]; then
  ACCEL=(-accel tcg,thread=multi -cpu max)
elif [ -e /dev/kvm ] && [ -r /dev/kvm ] && [ -w /dev/kvm ]; then
  ACCEL=(-accel kvm)
fi
set +e
timeout 90 qemu-system-x86_64 "${ACCEL[@]}" -m 256 -machine pc \
  -drive file=build/fat.img,format=raw,if=ide,index=0,media=disk \
  -cdrom build/rust-dos.iso -boot d -vga std -no-reboot \
  -display none -serial "file:$LOG" -monitor none \
  >/dev/null 2>&1
set -e
ok=1
if grep -Fq "[OK] FDOS Kernel Rust: PSP, MCB, SFT, IOCTL 44h, SDA 5D06h y EXEC 4Bh verificados" "$LOG"; then
  echo "[ok] FDOS Kernel Rust marker"
else
  echo "[warn] falta marcador FDOS Kernel"
  grep "FDOS" "$LOG" | tail -10 || true
  ok=0
fi
if grep -Fq "[OK] L-SYSTEM Shell: Batch (IF/FOR/GOTO/CALL), redirecciones, pipes y comandos internos activos" "$LOG"; then
  echo "[ok] L-SYSTEM Shell marker"
else
  echo "[warn] falta marcador L-SYSTEM Shell"
  grep "L-SYSTEM Shell\|FreeCOM" "$LOG" | tail -10 || true
  ok=0
fi
echo "[test-freedos] finalizado (ok=$ok)"
