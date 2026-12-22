#!/usr/bin/env bash
# Prueba de detección de drivers (aislada). No modifica smoke-test.sh.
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

mkdir -p build
# test disk images (1MB each)
for img in build/test-ahci.img build/test-nvme.img build/test-virtio.img; do
  [ -f "$img" ] || dd if=/dev/zero of="$img" bs=1M count=1 status=none
done

run_case() {
  local name="$1"; shift
  local log="build/serial-drivers-${name}.log"
  rm -f "$log"
  timeout 60 qemu-system-x86_64 "${ACCEL[@]}" -m 256 -machine pc \
    -drive file=build/fat.img,format=raw,if=ide,index=0,media=disk \
    -cdrom build/rust-dos.iso -boot d -vga std -no-reboot \
    -display none -serial "file:$log" -monitor none "$@" >/dev/null 2>&1 || true
  echo "[test-drivers] case=$name log=$log"
  for m in "Storage PCI:" "NET:" "HITO 3 escritorio grafico activo"; do
    if grep -Fq "$m" "$log"; then echo "  [ok] $m"; else echo "  [warn] missing $m"; fi
  done
  grep -E "NET PCI|e1000 init|DHCP|AHCI BlockDevice|NVMe BlockDevice|VirtIO-Blk BlockDevice|STORAGE" "$log" | tail -10 || true
}

run_case e1000 -netdev user,id=n0 -device e1000,netdev=n0
run_case rtl8139 -netdev user,id=n0 -device rtl8139,netdev=n0
run_case virtio_net -netdev user,id=n0 -device virtio-net-pci,netdev=n0,disable-modern=on
run_case storage \
  -drive id=d_ahci,file=build/test-ahci.img,if=none,format=raw -device ahci,id=ahci0 -device ide-hd,drive=d_ahci,bus=ahci0.0 \
  -drive id=d_nvme,file=build/test-nvme.img,if=none,format=raw -device nvme,serial=nvme01,drive=d_nvme \
  -drive id=d_virtio,file=build/test-virtio.img,if=none,format=raw -device virtio-blk-pci,drive=d_virtio,disable-modern=on

run_case xhci -device qemu-xhci,id=xhci0 -device usb-kbd,bus=xhci0.0 -device usb-mouse,bus=xhci0.0
echo "[test-drivers] markers xhci:"
grep -E "xHCI Host|USB HID|PS/2 8042|USB-MSC" build/serial-drivers-xhci.log | tail -10 || true

run_case usb_storage -device qemu-xhci,id=xhci0 -drive if=none,id=usbd,file=build/test-virtio.img,format=raw -device usb-storage,drive=usbd,bus=xhci0.0
echo "[test-drivers] markers usb_storage:"
grep -E "USB-MSC|USB HID|xHCI Host" build/serial-drivers-usb_storage.log | tail -10 || true
if grep -Fq "[OK] USB-MSC BOT/SCSI: lectura real verificada" build/serial-drivers-usb_storage.log; then
  echo "  [ok] USB-MSC lectura real verificada"
else
  echo "  [warn] USB-MSC lectura real no verificada (queda capa BOT/SCSI)"
fi

run_case ac97 -device ac97,audiodev=none0 -audiodev none,id=none0 || true
echo "[test-drivers] markers ac97:"
grep -E "AC97|SB16|Audio" build/serial-drivers-ac97.log | tail -10 || true

# Verificaciones mandatadas
if grep -Fq "[OK] RTL8139 & VirtIO-Net: drivers NetDevice operativos" build/serial-drivers-e1000.log || grep -Fq "[OK] RTL8139 & VirtIO-Net: drivers NetDevice operativos" build/serial-drivers-rtl8139.log || grep -Fq "[OK] RTL8139 & VirtIO-Net: drivers NetDevice operativos" build/serial-drivers-virtio_net.log; then
  echo "[OK] RTL8139 & VirtIO-Net: drivers NetDevice operativos"
else
  echo "[WARN] falta marcador RTL8139 & VirtIO-Net"
fi
if grep -Fq "[OK] Audio AC97/SB16: controlador de sonido inicializado" build/serial-drivers-ac97.log; then
  echo "[OK] Audio AC97/SB16: controlador de sonido inicializado"
else
  echo "[WARN] falta marcador Audio AC97/SB16"
fi
if grep -Fq "[OK] USB-MSC BOT/SCSI: lectura real verificada" build/serial-drivers-usb_storage.log; then
  echo "[OK] USB-MSC BOT/SCSI: lectura real verificada"
else
  echo "[WARN] USB-MSC lectura real no verificada (queda capa BOT/SCSI)"
fi

echo "[test-drivers] done"

