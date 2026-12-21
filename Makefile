# Atajos para rust-dos-kernel (Hitos 1 y 2). Todo se construye dentro de /DATOS/msdos.
SHELL := /bin/bash

.PHONY: all setup build run headless screenshot smoke fat16 fat12 clean

all: build

setup:
	./scripts/setup-toolchain.sh

build:
	./scripts/build.sh

run:
	./scripts/run.sh

headless:
	./scripts/run.sh --headless

screenshot:
	./scripts/run.sh --screenshot build/shot.ppm

smoke:
	./scripts/smoke-test.sh

fat16:
	FAT_KIND=16 FAT_MB=32 ./scripts/build.sh

fat12:
	FAT_KIND=12 ./scripts/build.sh

clean:
	rm -rf build/iso build/fat_root build/fat.img build/rust-dos.iso \
	       build/shot*.ppm build/shot*.png build/qemu*.log build/*.log \
	       build/rust-dos-kernel.elf target \
	       rust-dos-kernel/boot/boot.o rust-dos-kernel/dos/int21.o rust-dos-kernel/isr.o
