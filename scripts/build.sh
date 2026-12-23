#!/usr/bin/env bash
# Compila rust-dos-kernel (Hito 1), crea la imagen FAT (FAT32 por defecto) con
# archivos de ejemplo, y genera una ISO arrancable con GRUB (BIOS, Multiboot2).
#
# Variables opcionales:
#   FAT_KIND=32|16|12   tipo de volumen FAT a crear (por defecto 32)
#   FAT_MB=64           tamano de la imagen FAT en MiB (por defecto 64)
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
source "$ROOT/scripts/env.sh"
cd "$ROOT"

FAT_KIND="${FAT_KIND:-32}"
FAT_MB="${FAT_MB:-64}"

echo "==> [1/4] Ensamblando boot/boot.asm (NASM -> ELF64) y compilando el kernel Rust"
(
    cd rust-dos-kernel
    mkdir -p boot
    nasm -f elf64 -o boot/boot.o boot/boot.asm
    nasm -f elf64 -o dos/int21.o dos/int21.asm
    nasm -f elf64 -o isr.o src/arch/isr.asm
    # Cargo no rastrea los .o (se pasan como linker-args): forzamos relink
    touch src/main.rs
    # linker.ld y boot/boot.o se pasan por ruta relativa a este directorio
    # (ver .cargo/config.toml); se enlaza con rust-lld.
    cargo build --release --offline -p rust-dos-kernel
)
KERNEL="$ROOT/target/x86_64-unknown-none/release/rust-dos-kernel"
test -f "$KERNEL"
ls -l "$KERNEL"

echo "==> [2/4] Creando imagen FAT${FAT_KIND} de ${FAT_MB} MiB (build/fat.img)"
# Apps DOS de ejemplo: ensamblar desde fuente real si hay nasm (si no, se usan los .COM ya compilados)
if command -v nasm >/dev/null 2>&1; then
    for a in HELLO VERDOS CAT KEYECHO API FCBTEST TMPTEST SYSTEST DISKTEST MOUSETEST FPUTEST PARENT CHILD PARENT2 CONSOLE DISK25; do nasm -f bin -o "apps/dos-src/$a.COM" "apps/dos-src/$a.ASM"; done
    nasm -f bin -o /tmp/mzdemo.bin apps/dos-src/MZDEMO.ASM && python3 apps/dos-src/make_exe.py /tmp/mzdemo.bin apps/dos-src/MZDEMO.EXE >/dev/null
    nasm -f bin -o /tmp/child2.bin apps/dos-src/CHILD2.ASM && python3 apps/dos-src/make_exe.py /tmp/child2.bin apps/dos-src/CHILD2.EXE >/dev/null
fi
rm -rf build/fat.img build/fat_root
# Contenido de ejemplo del disco DOS (nombres 8.3 + nombres largos VFAT)
mkdir -p build/fat_root/SYSTEM build/fat_root/APPS build/fat_root/DOCS
printf '@ECHO OFF\r\nECHO Bienvenido a L-SYSTEM DOS\r\nPROMPT $P$G\r\n' > build/fat_root/AUTOEXEC.BAT
printf 'L-SYSTEM DOS - Hito 1\r\n=======================\r\n\r\nEste volumen FAT ha sido creado por scripts/build.sh y lo lee el driver\r\nFAT12/16/32 escrito en Rust (no_std) del kernel.\r\n\r\nPrueba: DIR, COPY, CHKDSK, programas .EXE/.COM (hitos 2-4).\r\n' > build/fat_root/README.TXT
printf 'Archivo de notas del sistema.\r\nLinea 2: FAT12 / FAT16 / FAT32.\r\n' > build/fat_root/DOCS/NOTES.TXT
printf 'Documento con nombre largo VFAT para probar el parser LFN.\r\n' > "build/fat_root/DOCS/Guia de inicio rapido.txt"
printf 'SYSTEM\r\n' > build/fat_root/SYSTEM/CONFIG.SYS
printf 'DEVICE=HIMEM.SYS\r\nFILES=40\r\nBUFFERS=20\r\n' > build/fat_root/SYSTEM/CONFIG.BAK
printf 'Aplicacion de ejemplo (se ejecutara en hitos posteriores).\r\n' > build/fat_root/APPS/DEMO.TXT
cp apps/dos-src/HELLO.COM build/fat_root/HELLO.COM
cp apps/dos-src/VERDOS.COM build/fat_root/VERDOS.COM
cp apps/dos-src/CAT.COM build/fat_root/CAT.COM
cp apps/dos-src/KEYECHO.COM build/fat_root/KEYECHO.COM
cp apps/dos-src/API.COM build/fat_root/API.COM
cp apps/dos-src/FCBTEST.COM build/fat_root/FCBTEST.COM
cp apps/dos-src/TMPTEST.COM build/fat_root/TMPTEST.COM
cp apps/dos-src/SYSTEST.COM build/fat_root/SYSTEST.COM
cp apps/dos-src/DISKTEST.COM build/fat_root/DISKTEST.COM
cp apps/dos-src/MOUSETEST.COM build/fat_root/MOUSETEST.COM
cp apps/dos-src/FPUTEST.COM build/fat_root/FPUTEST.COM
cp apps/dos-src/PARENT.COM build/fat_root/PARENT.COM
cp apps/dos-src/CHILD.COM build/fat_root/CHILD.COM
cp apps/dos-src/PARENT2.COM build/fat_root/PARENT2.COM
cp apps/dos-src/CONSOLE.COM build/fat_root/CONSOLE.COM
cp apps/dos-src/DISK25.COM build/fat_root/DISK25.COM
cp apps/dos-src/CHILD2.EXE build/fat_root/CHILD2.EXE
cp apps/dos-src/MZDEMO.EXE build/fat_root/MZDEMO.EXE
printf 'Nombre largo VFAT en la raiz del volumen (para probar el parser LFN).\r\n' > "build/fat_root/Notas de la version 0.1.txt"
mkdir -p build/fat_root/FDOS
cat > build/fat_root/FDOS/USBGUARD.CNF << 'EOF'
# USBGuard (formato simplificado)
# allow id 1234:5678
# block with-interface 08:*:*
allow id *:*
EOF
cat > build/fat_root/FDOS/FDCONFIG.SYS << 'EOF'
DOS=HIGH,UMB
FILES=40
BUFFERS=20
DEVICE=FDUSB.SYS
EOF
cat > build/fat_root/FDOS/FDAUTO.BAT << 'EOF'
@ECHO OFF
PATH C:\FDOS;C:\
WIN11DOS
EOF

# Imagen de disco vacia con la geometria adecuada a cada tipo FAT
if [ "$FAT_KIND" = "12" ]; then
    # Disquete de 1.44 MiB (2880 sectores -> ~2847 clusters -> FAT12)
    dd if=/dev/zero of=build/fat.img bs=1024 count=1440 status=none
    mformat -i build/fat.img -h 2 -s 18 -t 80 ::
elif [ "$FAT_KIND" = "16" ]; then
    # Geometria 64 cabezas x 32 sectores/pista x FAT_MB pistas = FAT_MB MiB
    dd if=/dev/zero of=build/fat.img bs=1M count="$FAT_MB" status=none
    mformat -i build/fat.img -h 64 -s 32 -t "$FAT_MB" ::
else
    dd if=/dev/zero of=build/fat.img bs=1M count="$FAT_MB" status=none
    # -F fuerza FAT32 (con 64 MiB el resto de heuristicas daria FAT16)
    mformat -i build/fat.img -F ::
fi
mmd -i build/fat.img ::/SYSTEM ::/APPS ::/DOCS ::/TEST
mcopy -i build/fat.img build/fat_root/AUTOEXEC.BAT ::/AUTOEXEC.BAT
mcopy -i build/fat.img build/fat_root/README.TXT ::/README.TXT
mcopy -i build/fat.img build/fat_root/DOCS/NOTES.TXT ::/DOCS/NOTES.TXT
mcopy -i build/fat.img "build/fat_root/DOCS/Guia de inicio rapido.txt" "::/DOCS/Guia de inicio rapido.txt"
mcopy -i build/fat.img build/fat_root/SYSTEM/CONFIG.SYS ::/SYSTEM/CONFIG.SYS
mcopy -i build/fat.img build/fat_root/SYSTEM/CONFIG.BAK ::/SYSTEM/CONFIG.BAK
mcopy -i build/fat.img build/fat_root/APPS/DEMO.TXT ::/APPS/DEMO.TXT
mcopy -i build/fat.img build/fat_root/HELLO.COM ::/TEST/HELLO.COM
mcopy -i build/fat.img build/fat_root/VERDOS.COM ::/TEST/VERDOS.COM
mcopy -i build/fat.img build/fat_root/CAT.COM ::/TEST/CAT.COM
mcopy -i build/fat.img build/fat_root/KEYECHO.COM ::/TEST/KEYECHO.COM
mcopy -i build/fat.img build/fat_root/API.COM ::/TEST/API.COM
mcopy -i build/fat.img build/fat_root/FCBTEST.COM ::/TEST/FCBTEST.COM
mcopy -i build/fat.img build/fat_root/TMPTEST.COM ::/TEST/TMPTEST.COM
mcopy -i build/fat.img build/fat_root/SYSTEST.COM ::/TEST/SYSTEST.COM
mcopy -i build/fat.img build/fat_root/DISKTEST.COM ::/TEST/DISKTEST.COM
mcopy -i build/fat.img build/fat_root/MOUSETEST.COM ::/TEST/MOUSETEST.COM
mcopy -i build/fat.img build/fat_root/FPUTEST.COM ::/TEST/FPUTEST.COM
mcopy -i build/fat.img build/fat_root/PARENT.COM ::/TEST/PARENT.COM
mcopy -i build/fat.img build/fat_root/CHILD.COM ::/TEST/CHILD.COM
mcopy -i build/fat.img build/fat_root/PARENT2.COM ::/TEST/PARENT2.COM
mcopy -i build/fat.img build/fat_root/CONSOLE.COM ::/TEST/CONSOLE.COM
mcopy -i build/fat.img build/fat_root/DISK25.COM ::/TEST/DISK25.COM
mcopy -i build/fat.img build/fat_root/CHILD2.EXE ::/TEST/CHILD2.EXE
mcopy -i build/fat.img build/fat_root/MZDEMO.EXE ::/TEST/MZDEMO.EXE
mcopy -i build/fat.img "build/fat_root/Notas de la version 0.1.txt" "::/Notas de la version 0.1.txt"
# Programa de prueba externo (si existe)
if [ -f "/home/administrador/Descargas/exe/readntfs/READNTFS.EXE" ]; then
    mcopy -i build/fat.img "/home/administrador/Descargas/exe/readntfs/READNTFS.EXE" ::/READNTFS.EXE
    echo "  [+] READNTFS.EXE incluido en la imagen FAT"
fi

# WATTCP config for packet-driver networking
cat > build/WATTCP.CFG << 'CFG'
my_ip = dhcp
netmask = 255.255.255.0
gateway = 10.0.2.2
nameserver = 10.0.2.3
CFG
mcopy -o -i build/fat.img build/WATTCP.CFG ::/WATTCP.CFG >/dev/null 2>&1 || true
echo "  [+] WATTCP.CFG incluido en la imagen FAT"

# Links2 (por defecto) en subdirectorio para no ensuciar raiz C:\ y no romper selftest FAT
if [ -f "/home/administrador/Descargas/links-2.30.exe" ]; then
    mmd -i build/fat.img ::/LINKS >/dev/null 2>&1 || true
    mcopy -o -i build/fat.img "/home/administrador/Descargas/links-2.30.exe" ::/LINKS/LINKS.EXE >/dev/null 2>&1 || true
    echo "  [+] LINKS.EXE incluido en C:\LINKS\LINKS.EXE"

# Apps extra (webamp / hermes-browser) para verificacion en ISO/FAT
if [ -f apps/webamp/WEBAMP.JS ]; then
  mmd -i build/fat.img ::/APPS/WEBAMP 2>/dev/null || true
  mcopy -o -i build/fat.img apps/webamp/WEBAMP.JS ::/APPS/WEBAMP/WEBAMP.JS
  [ -f apps/webamp/WEBAMP.HTM ] && mcopy -o -i build/fat.img apps/webamp/WEBAMP.HTM ::/APPS/WEBAMP/WEBAMP.HTM
  echo "  [+] Webamp incluido en C:\APPS\WEBAMP"
fi
if [ -f apps/hermes/HERMES.TGZ ]; then
  mmd -i build/fat.img ::/APPS/HERMES 2>/dev/null || true
  mcopy -o -i build/fat.img apps/hermes/HERMES.TGZ ::/APPS/HERMES/HERMES.TGZ
  echo "  [+] Hermes Browser source incluido en C:\APPS\HERMES"
fi
fi
if [ -f "/home/administrador/Descargas/links.crt" ]; then
    mmd -i build/fat.img ::/LINKS >/dev/null 2>&1 || true
    mcopy -o -i build/fat.img "/home/administrador/Descargas/links.crt" ::/LINKS/LINKS.CRT >/dev/null 2>&1 || true
    echo "  [+] LINKS.CRT incluido en C:\LINKS\LINKS.CRT"
fi
# Copiar WATTCP.CFG también dentro de LINKS
mcopy -o -i build/fat.img build/WATTCP.CFG ::/LINKS/WATTCP.CFG >/dev/null 2>&1 || true

mmd -i build/fat.img ::/FDOS 2>/dev/null || true
mcopy -i build/fat.img build/fat_root/FDOS/USBGUARD.CNF ::/FDOS/USBGUARD.CNF
mcopy -i build/fat.img build/fat_root/FDOS/FDCONFIG.SYS ::/FDOS/FDCONFIG.SYS
mcopy -i build/fat.img build/fat_root/FDOS/FDAUTO.BAT ::/FDOS/FDAUTO.BAT
mdir -i build/fat.img :: | head -20

echo "==> [3/4] Montando ISO arrancable con GRUB (Multiboot2, BIOS/UEFI si disponible)"
rm -rf build/iso
mkdir -p build/iso/boot/grub
cp "$KERNEL" build/iso/boot/rust-dos-kernel.elf
KCMDLINE="${KCMDLINE:-}"
cat > build/iso/boot/grub/grub.cfg <<EOF
set timeout=0
set default=0
set gfxmode=1024x768x32,1024x768,800x600x32,800x600,auto
set gfxpayload=keep
insmod all_video
insmod gfxterm
insmod video_bochs
insmod video_cirrus
terminal_output gfxterm

menuentry "L-SYSTEM DOS" {
    multiboot2 /boot/rust-dos-kernel.elf ${KCMDLINE}
    boot
}
EOF

# BIOS (i386-pc) siempre; UEFI si los modulos estan instalados.
GRUB_MODULES="multiboot2 normal all_video gfxterm video_bochs video_cirrus vbe vga biosdisk part_msdos part_gpt iso9660 linux echo test"
if [ -d /usr/lib/grub/x86_64-efi ] || [ -d /usr/lib/grub/i386-efi ]; then
    echo "  [+] grub-mkrescue incluira plataformas UEFI disponibles"
fi
grub-mkrescue -o build/rust-dos.iso --install-modules="$GRUB_MODULES" build/iso >/dev/null 2>&1

echo "==> [4/4] Listo"
ls -lh build/rust-dos.iso build/fat.img
echo
echo "Arranca con:  ./scripts/run.sh"
echo "o manualmente:"
echo "  qemu-system-x86_64 -accel kvm -cpu host -m 256 -machine pc \\"
echo "    -drive file=build/fat.img,format=raw,if=ide,index=0,media=disk \\"
echo "    -cdrom build/rust-dos.iso -boot d -vga std -serial stdio"
