#!/usr/bin/env bash
# Configura las variables de entorno del toolchain Rust local del proyecto.
# Uso: source scripts/env.sh

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"

# Todos los artefactos de compilacion quedan dentro de /DATOS/msdos/target
export CARGO_TARGET_DIR="$ROOT/target"

if [ -d "$ROOT/.toolchain/cargo/bin" ]; then
    export RUSTUP_HOME="$ROOT/.toolchain/rustup"
    export CARGO_HOME="$ROOT/.toolchain/cargo"
    export PATH="$ROOT/.toolchain/cargo/bin:$PATH"
    # rust-lld vive dentro del toolchain de rustup
    for lld_dir in "$ROOT"/.toolchain/rustup/toolchains/*/lib/rustlib/x86_64-unknown-linux-gnu/bin; do
        if [ -d "$lld_dir" ]; then
            export PATH="$lld_dir:$PATH"
        fi
    done
fi

if ! command -v cargo >/dev/null 2>&1; then
    echo "ERROR: cargo no encontrado. Ejecuta scripts/setup-toolchain.sh o instala Rust con el target x86_64-unknown-none." >&2
    return 1 2>/dev/null || exit 1
fi

if ! rustup target list --installed 2>/dev/null | grep -q '^x86_64-unknown-none$'; then
    echo "ERROR: falta el target x86_64-unknown-none. Ejecuta: rustup target add x86_64-unknown-none" >&2
    return 1 2>/dev/null || exit 1
fi
