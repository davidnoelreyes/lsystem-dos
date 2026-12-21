#!/usr/bin/env bash
# Compila rust-dos-kernel para 32-bit (i686, protected mode, Multiboot2).
# Requiere target i686-unknown-none instalado en el toolchain.
set -euo pipefail
ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
source "$ROOT/scripts/env.sh"
cd "$ROOT"

echo "==> [1/3] Ensamblando boot32 (NASM ELF32)"
(
  cd rust-dos-kernel
  mkdir -p boot
  nasm -f elf32 -o boot/boot32.o boot/boot32.asm
  touch src/main.rs
)

echo "==> [2/3] Compilando kernel Rust (i686-unknown-none)"
(
  cd rust-dos-kernel
  RUSTFLAGS="-C linker=rust-lld -C link-arg=-Tlinker32.ld -C link-arg=boot/boot32.o -C link-arg=--gc-sections -C relocation-model=static -C panic=abort" \
    cargo build --release --offline --target i686-unknown-none -Zbuild-std=core -Zbuild-std-features=compiler-builtins-mem
)
KERNEL="$ROOT/target/i686-unknown-none/release/rust-dos-kernel"
test -f "$KERNEL"
ls -l "$KERNEL"

echo "==> [3/3] ISO GRUB (Multiboot2, 32-bit)"
rm -rf build/iso32
mkdir -p build/iso32/boot/grub
cp "$KERNEL" build/iso32/boot/rust-dos-kernel32.elf
cat > build/iso32/boot/grub/grub.cfg <<'EOF'
set timeout=0
set default=0
set gfxpayload=keep
menuentry "rust-dos-kernel (Hito 4) - i686 32-bit no_std" {
    insmod all_video
    insmod multiboot2
    multiboot2 /boot/rust-dos-kernel32.elf
    boot
}
EOF
grub-mkrescue -o build/rust-dos-32.iso build/iso32 >/dev/null 2>&1
ls -lh build/rust-dos-32.iso
echo "OK (32-bit)"
