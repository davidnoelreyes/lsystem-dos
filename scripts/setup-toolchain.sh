#!/usr/bin/env bash
# Instala un toolchain Rust local dentro de /DATOS/msdos/.toolchain (sin tocar
# el resto del sistema) con el target bare-metal x86_64-unknown-none.
set -euo pipefail
ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT"

if [ -x "$ROOT/.toolchain/cargo/bin/rustc" ]; then
    echo "[setup] Toolchain local ya presente en $ROOT/.toolchain"
else
    echo "[setup] Descargando rustup-init..."
    curl -sSfL -o "$ROOT/rustup-init.exe" https://static.rust-lang.org/rustup/dist/x86_64-unknown-linux-gnu/rustup-init
    chmod +x "$ROOT/rustup-init.exe"
    export RUSTUP_HOME="$ROOT/.toolchain/rustup"
    export CARGO_HOME="$ROOT/.toolchain/cargo"
    "$ROOT/rustup-init.exe" -y --no-modify-path --profile minimal \
        --default-toolchain stable --target x86_64-unknown-none
    rm -f "$ROOT/rustup-init.exe"
fi

source "$ROOT/scripts/env.sh"
rustc --version
cargo --version
rustup target list --installed
echo "[setup] Listo."
