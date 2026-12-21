# Soporte NTFS (solo lectura)

Estado: **mínimo / verificado en QEMU**.

## Referencia
- Estructuras on-disk inspiradas en `ntfsprogs/libntfs` (yura-pakhuchiy/ntfsprogs), GPL-2.0.
  - Repo: https://github.com/yura-pakhuchiy/ntfsprogs

## Qué implementa
- Detección de boot sector NTFS (`"NTFS    "` OEM ID).
- Parseo de BPB NTFS: bytes/sector, sectores/cluster, LCN de `$MFT`, tamaño de record MFT/INDEX.
- Lectura de records `$MFT` (FILE) con aplicación de fixup USA.
- Lectura de atributos:
  - residente
  - no residente (data runs, incluyendo offsets con signo)
- Lectura de `$FILE_NAME` (0x30) para nombre (ASCII/UTF-16 básico) y parent.
- Escaneo lineal de MFT para listar entradas de la raíz (`parent = 5`).

## Limitaciones actuales
- Solo lectura.
- Listado de raíz por escaneo MFT (no recorre índice `$I30` completo).
- Buffers fijos (record MFT <= 1024 bytes en esta implementación).
- Nombres no ASCII se degradan a `?`.
- Sin escritura NTFS, sin compresión, sin atributos avanzados.

## Prueba
```bash
python3 scripts/make-ntfs-test-image.py build/ntfs.img
./scripts/smoke-test.sh   # incluye smoke NTFS
```

O manual:
```bash
qemu-system-x86_64 -accel kvm -cpu host -m 256 -machine pc \
  -drive file=build/ntfs.img,format=raw,if=ide,index=0,media=disk \
  -cdrom build/rust-dos.iso -boot d -vga std -serial stdio
```

Marcadores esperados en serie:
- `NTFS detectado:`
- `HOLA.TXT`
- `LEEME.TXT`
- `NTFS root entries (MFT scan):`
