//! rust-dos-kernel :: Hito 1
//!
//! Nucleo `#![no_std]` / `#![no_main]` para x86_64 arrancado con Multiboot2
//! (GRUB BIOS + VESA/VBE). Imprime por framebuffer y COM1, detecta el disco
//! ATA primario maestro, monta el volumen FAT12/16/32 y enumera su directorio
//! raiz. La logica FAT se inspira en `fatfs.c`/`fatdir.c` de FDOS/kernel.

#![no_std]
#![no_main]
// La API publica de modulos (FAT, ATA, framebuffer, consola) incluye metodos
// que se consumiran en los hitos 2-4; se permite codigo aun no referenciado.
#![allow(dead_code)]

extern crate alloc;

mod arch;
mod boot;
mod console;
mod dos;
mod drivers;
mod alloc_heap;
mod ui;
mod usb;
mod fs;
mod font;
mod input;
mod sys;
mod memory_xms;
mod paging_gdt;
mod vcpi;
mod dpmi_host;
mod audio;
mod coff_loader;
mod storage;
mod net;

use crate::arch::cpu::halt_loop;
use crate::arch::serial::SerialPort;
use crate::boot::BootInfo;
use crate::console::Console;
use crate::drivers::ata::AtaDrive;
use crate::drivers::fb::Framebuffer;
use crate::fs::fat::FatFs;
use core::fmt::Write as _;
use core::panic::PanicInfo;
use win11_shell::Color;

const MULTIBOOT2_BOOTLOADER_MAGIC: u32 = 0x36D7_6289;

macro_rules! kprint {
    ($dst:expr, $($arg:tt)*) => {{
        let _ = core::fmt::write(&mut $dst, format_args!($($arg)*));
    }};
}

macro_rules! kprintln {
    ($dst:expr, $($arg:tt)*) => {{
        let _ = core::fmt::write(&mut $dst, format_args!("{}\n", format_args!($($arg)*)));
    }};
}

#[panic_handler]
fn panic(info: &PanicInfo) -> ! {
    let mut serial = SerialPort::com1();
    serial.init();
    let _ = writeln!(serial, "\n[PANIC] {}", info);
    halt_loop();
}

#[no_mangle]
pub extern "C" fn kernel_main(magic: u32, info_addr: u32) -> ! {
    // 1. Serie primero, para que cualquier fallo temprano quede registrado.
    let mut serial = SerialPort::com1();
    serial.init();
    let _ = writeln!(serial, "\n[L-SYSTEM DOS] arranque Multiboot2 (magic=0x{:08X}, info=0x{:08X})", magic, info_addr);

    if magic != MULTIBOOT2_BOOTLOADER_MAGIC {
        let _ = writeln!(serial, "[ERROR] magic Multiboot2 invalido: 0x{:08X}", magic);
        arch::vga_text::panic_screen("L-SYSTEM DOS: Multiboot2 magic invalido. Arranque BIOS/GRUB requerido.");
        halt_loop();
    }

    // 2. Interpretar la informacion de arranque de GRUB.
    //    El stub de arranque mapea identidad los primeros 4 GiB.
    let info: BootInfo = unsafe { boot::parse(info_addr as usize) };

    let fb_tag = match info.fb {
        Some(tag) => tag,
        None => {
            let _ = writeln!(serial, "[ERROR] GRUB no entrego framebuffer (etiqueta tipo 8 ausente)");
            arch::vga_text::panic_screen("L-SYSTEM DOS: GRUB no entrego framebuffer. Use BIOS/CSM y modo VBE.");
            halt_loop();
        }
    };

    let fb = match Framebuffer::from_tag(&fb_tag) {
        Ok(fb) => fb,
        Err(e) => {
            let _ = writeln!(serial, "[ERROR] framebuffer no utilizable: {}", e);
            arch::vga_text::panic_screen("L-SYSTEM DOS: framebuffer no utilizable. Pruebe BIOS/CSM o modo VBE.");
            halt_loop();
        }
    };

    // 3. Consola grafica + serie.
    let mut fb = fb;
    // Señal visible temprana (VirtualBox/hardware real): confirma framebuffer activo.
    for y in 0..fb.height().min(120) {
        for x in 0..fb.width() {
            fb.put_pixel(x, y, Color::rgb(0x10, 0x2A, 0x44));
        }
    }
    fb.draw_text("L-SYSTEM DOS: iniciando...", 16, 16, Color::rgb(0xE6,0xED,0xF3), Color::rgb(0x10,0x2A,0x44));
    let mut con = Console::new(fb, serial);
    // Boot silencioso en pantalla: mantener logs en serie para smoke tests.
    con.set_draw_fb(false);
    con.framebuffer_mut().draw_text("L-SYSTEM DOS: iniciando... [consola ok]", 16, 16, Color::rgb(0xE6,0xED,0xF3), Color::rgb(0x10,0x2A,0x44));

    let white = Color::rgb(0xE6, 0xED, 0xF3);
    let dim = Color::rgb(0x8B, 0x94, 0x9E);
    let cyan = Color::rgb(0x4C, 0xC2, 0xFF);
    let green = Color::rgb(0x7E, 0xE7, 0x87);
    let yellow = Color::rgb(0xF2, 0xCC, 0x60);
    let magenta = Color::rgb(0xD2, 0xA8, 0xFF);

    con.set_fg(cyan);
    kprintln!(con, "==========================================================================================");
    kprintln!(con, "  L-SYSTEM DOS 0.1      ::  HITO 1  ::  nucleo Rust no_std (x86_64) inspirado en FDOS/kernel");
    kprintln!(con, "==========================================================================================");
    con.set_fg(dim);
    kprintln!(con, "  Capa 1: arranque Multiboot2 -> Long Mode | FAT12/16/32 | ATA PIO | LFB VESA/VBE");
    kprintln!(con, "");

    // 4. Informe de arranque.
    con.set_fg(green);
    kprint!(con, "[OK] ");
    con.set_fg(white);
    kprintln!(con, "Multiboot2 validado (GRUB BIOS) y transicion a Long Mode x86_64 completada.");

    con.set_fg(green);
    kprint!(con, "[OK] ");
    con.set_fg(white);
    kprintln!(
        con,
        "Framebuffer VESA/VBE: {}x{}x{} bpp, pitch {} B, LFB 0x{:08X}, RGB directo.",
        fb_tag.width, fb_tag.height, fb_tag.bpp, fb_tag.pitch, fb_tag.addr as u32
    );

    if info.has_mmap {
        con.set_fg(green);
        kprint!(con, "[OK] ");
        con.set_fg(white);
        kprintln!(con, "Memoria disponible (mapa Multiboot2): {} KiB por encima de 1 MiB.", info.mem_upper_kb);
    } else {
        con.set_fg(yellow);
        kprint!(con, "[!!] ");
        con.set_fg(white);
        kprintln!(con, "Mapa de memoria Multiboot2 no disponible.");
    }

    if let Some(cmd) = info.cmdline {
        crate::boot::store_cmdline(cmd);
        con.set_fg(green);
        kprint!(con, "[OK] ");
        con.set_fg(white);
        kprintln!(con, "Linea de comandos del cargador: \"{}\"", cmd);
    }

    // ACPI RSDP detection (driver real)
    if let Some(acpi) = crate::drivers::acpi::detect() {
        con.set_fg(green);
        kprint!(con, "[OK] ");
        con.set_fg(white);
        let mut oem=[0u8;6]; oem.copy_from_slice(&acpi.oem_id);
        let oem_s = core::str::from_utf8(&oem).unwrap_or("??????");
        kprintln!(con, "ACPI RSDP detectado: rev {}, OEM {}, RSDT=0x{:08X}, addr=0x{:08X}.",
            acpi.revision, oem_s, acpi.rsdt_address, acpi.rsdp_addr as u32);
    } else {
        con.set_fg(yellow);
        kprint!(con, "[!!] ");
        con.set_fg(white);
        kprintln!(con, "ACPI RSDP no detectado (continuando sin ACPI).");
    }
    crate::drivers::acpi::init();

    // Fases 1-4: XMS/A20, GDT/TSS/paginación, VCPI, DPMI host, loader COFF
    memory_xms::init_from_multiboot(info.mem_upper_kb as u32);
    memory_xms::enable_a20();
    paging_gdt::init();
    paging_gdt::init_paging_identity_16mb();
    dpmi_host::init();
    con.set_fg(green);
    kprint!(con, "[OK] ");
    con.set_fg(white);
    kprintln!(con, "XMS/A20 + GDT/TSS/paginacion(16MB) + VCPI + DPMI host + COFF loader inicializados (fase base).");

    kprintln!(con, "");
    con.set_fg(dim);
    kprintln!(con, "--------------------------------------------------------------------------------------");
    con.set_fg(cyan);
    kprintln!(con, "  SUBSISTEMA DE ALMACENAMIENTO (ATA PIO LBA28 + FAT / NTFS)");
    con.set_fg(dim);
    kprintln!(con, "--------------------------------------------------------------------------------------");

    con.framebuffer_mut().draw_text("L-SYSTEM DOS: iniciando... [disco ATA]", 16, 32, Color::rgb(0xE6,0xED,0xF3), Color::rgb(0x10,0x2A,0x44));
    // 5. Detección real de almacenamiento (PCI scan + ATA + AHCI/SATA + NVMe)
    con.framebuffer_mut().draw_text("L-SYSTEM DOS: iniciando... [scan PCI storage]", 16, 32, Color::rgb(0xE6,0xED,0xF3), Color::rgb(0x10,0x2A,0x44));
    let mut pci_devs = [storage::probe::PciDev{bus:0,dev:0,func:0,vendor:0,device:0,class:0,subclass:0,progif:0}; 16];
    let pci_n = storage::probe::scan_storage(&mut pci_devs);
    for i in 0..pci_n {
        let d = pci_devs[i];
        con.set_fg(dim);
        kprintln!(con, "  [PCI] storage {:02X}:{:02X}.{} {:04X}:{:04X} class {:02X}{:02X} progIF {:02X}", d.bus,d.dev,d.func,d.vendor,d.device,d.class,d.subclass,d.progif);
    }

    let mut disk: Option<alloc::boxed::Box<dyn crate::fs::BlockDevice>> = None;
    // ATA legacy primero
    if let Some(d) = AtaDrive::probe_primary_master() {
        con.framebuffer_mut().draw_text("L-SYSTEM DOS: iniciando... [disco ATA ok]", 16, 32, Color::rgb(0xE6,0xED,0xF3), Color::rgb(0x10,0x2A,0x44));
        con.set_fg(green); kprint!(con, "[OK] "); con.set_fg(white);
        kprintln!(con, "ATA primario maestro: \"{}\" - {} sectores LBA28 ({} KiB).", d.model(), d.sectors(), (d.sectors() as u64) * 512 / 1024);
        disk = Some(alloc::boxed::Box::new(d));
    }
    // AHCI/SATA
    if disk.is_none() {
        for i in 0..pci_n {
            let d = pci_devs[i];
            if d.class == 0x01 && d.subclass == 0x06 {
                storage::probe::pci_enable(d.bus,d.dev,d.func);
                let abar = storage::probe::pci_bar(d.bus,d.dev,d.func,5);
                if abar == 0 { continue; }
                con.set_fg(yellow);
                kprintln!(con, "[INFO] AHCI SATA {:04X}:{:04X} ABAR=0x{:X}", d.vendor,d.device,abar);
                for port in 0..32u8 {
                    if let Ok(p) = unsafe { storage::ahci::AhciPort::probe(abar, port) } {
                        con.set_fg(green); kprint!(con, "[OK] "); con.set_fg(white);
                        kprintln!(con, "AHCI puerto {} listo (SATA).", port);
                        con.framebuffer_mut().draw_text("L-SYSTEM DOS: iniciando... [AHCI SATA ok]", 16, 32, Color::rgb(0xE6,0xED,0xF3), Color::rgb(0x10,0x2A,0x44));
                        disk = Some(alloc::boxed::Box::new(p));
                        break;
                    }
                }
                if disk.is_some() { break; }
            }
        }
    }
    // NVMe
    if disk.is_none() {
        for i in 0..pci_n {
            let d = pci_devs[i];
            if d.class == 0x01 && d.subclass == 0x08 {
                storage::probe::pci_enable(d.bus,d.dev,d.func);
                let bar0 = storage::probe::pci_bar(d.bus,d.dev,d.func,0);
                con.set_fg(yellow);
                kprintln!(con, "[INFO] NVMe {:04X}:{:04X} BAR0=0x{:X}", d.vendor,d.device,bar0);
                if bar0 != 0 {
                    match unsafe { storage::nvme::NvmeNs::probe(bar0) } {
                        Ok(nv) => {
                            con.set_fg(green); kprint!(con, "[OK] "); con.set_fg(white);
                            kprintln!(con, "NVMe listo.");
                            con.framebuffer_mut().draw_text("L-SYSTEM DOS: iniciando... [NVMe ok]", 16, 32, Color::rgb(0xE6,0xED,0xF3), Color::rgb(0x10,0x2A,0x44));
                            disk = Some(alloc::boxed::Box::new(nv));
                            break;
                        }
                        Err(e) => { con.set_fg(yellow); kprintln!(con, "[!!] NVMe probe fallo: {}", e); }
                    }
                }
            }
        }
    }
    // USB-MSC: se intenta después de usb::init() (más abajo) si no hubo disco; no se monta antes para no romper ATA/FAT.
    if disk.is_none() {
        con.set_fg(yellow);
        kprintln!(con, "[!!] No se detecto disco ATA/AHCI/NVMe utilizable.");
        con.set_fg(white);
        kprintln!(con, "     VirtualBox: usa IDE (PIIX4) o SATA AHCI con disco adjunto.");
        halt_loop();
    }
    let mut ata = disk.unwrap();
    con.set_fg(green); kprint!(con, "[OK] "); con.set_fg(white);
    kprintln!(con, "Disco de arranque detectado (ATA/AHCI).");

    // 6. Montar FAT y listar la raiz (si falla, intentar NTFS).
    con.framebuffer_mut().draw_text("L-SYSTEM DOS: iniciando... [montando FAT]", 16, 48, Color::rgb(0xE6,0xED,0xF3), Color::rgb(0x10,0x2A,0x44));
    match FatFs::mount(ata) {
        Ok(mut fat) => {
            con.framebuffer_mut().draw_text("L-SYSTEM DOS: iniciando... [FAT ok]", 16, 48, Color::rgb(0xE6,0xED,0xF3), Color::rgb(0x10,0x2A,0x44));
            let kind = fat.kind();
            let bpb = *fat.bpb();
            con.set_fg(green);
            kprint!(con, "[OK] ");
            con.set_fg(white);
            kprintln!(
                con,
                "Volumen FAT montado: {} | {} B/sector, {} sectores/cluster, {} clusters, {} sectores totales, {} FAT(s).",
                kind.as_str(),
                bpb.bytes_per_sector,
                bpb.sectors_per_cluster,
                bpb.cluster_count,
                bpb.total_sectors,
                bpb.num_fats
            );
            kprintln!(
                con,
                "     reserved={} sect, FAT={} sect, root_dir={} sect, first_data={} sect{}{}",
                bpb.reserved_sectors,
                bpb.fat_size_sectors,
                bpb.root_dir_sectors,
                bpb.first_data_sector,
                if kind == crate::fs::fat::FatType::Fat32 { ", root_cluster=" } else { "" },
                if kind == crate::fs::fat::FatType::Fat32 { bpb.root_cluster } else { 0 }
            );
            kprintln!(con, "");

            con.set_fg(magenta);
            kprintln!(con, "Directorio raiz de la particion FAT (estructura FDOS: se lee el BPB y la cadena de clusters):");
            con.set_fg(dim);
            kprintln!(con, "  {:<29} {:>10}  {}", "NOMBRE", "TAMANO", "ATRIB");
            kprintln!(con, "  {:<29} {:>10}  {}", "-----------------------------", "----------", "-----");
            con.set_fg(white);

            let mut dirs = 0u32;
            let mut files = 0u32;
            let mut bytes = 0u64;

            let result = fat.for_each_root_entry(|entry| {
                let attrs = entry.attr;
                let tag = if entry.is_dir() { "[DIR ]" } else { "[FILE]" };
                let mut flags = [b'-'; 5];
                if attrs & crate::fs::fat::ATTR_DIRECTORY != 0 { flags[0] = b'D'; }
                if attrs & crate::fs::fat::ATTR_READ_ONLY != 0 { flags[1] = b'R'; }
                if attrs & crate::fs::fat::ATTR_HIDDEN != 0 { flags[2] = b'H'; }
                if attrs & crate::fs::fat::ATTR_SYSTEM != 0 { flags[3] = b'S'; }
                if attrs & crate::fs::fat::ATTR_ARCHIVE != 0 { flags[4] = b'A'; }
                let flags_str = core::str::from_utf8(&flags).unwrap_or("-----");

                if entry.is_dir() {
                    dirs += 1;
                    kprintln!(con, "  {} {:<29} {:>10}  {}", tag, entry, "<DIR>", flags_str);
                } else {
                    files += 1;
                    bytes += entry.size as u64;
                    kprintln!(con, "  {} {:<29} {:>10}  {}", tag, entry, entry.size, flags_str);
                }
            });

            match result {
                Ok(total) => {
                    kprintln!(con, "");
                    con.set_fg(green);
                    kprint!(con, "[OK] ");
                    con.set_fg(white);
                    kprintln!(
                        con,
                        "Directorio raiz leido: {} entradas ({} directorios, {} archivos, {} bytes en archivos).",
                        total, dirs, files, bytes
                    );
                }
                Err(e) => {
                    con.set_fg(yellow);
                    kprintln!(con, "[!!] Error recorriendo el directorio raiz: {}", e);
                }
            }

            // 7. Hito 2: instalar la IDT y el subsistema INT 21h sobre la
            //    consola y el volumen FAT ya inicializados por el Hito 1.
            kprintln!(con, "");
            con.set_fg(cyan);
            kprintln!(con, "==========================================================================================");
            con.set_fg(white);
            kprintln!(con, "  HITO 2  ::  SUBSISTEMA INT 21h EN RUST (FDOS/kernel -> Rust)");
            kprintln!(con, "==========================================================================================");
            dos::init(con, fat);
            dos::selftest();
            dos::fdos_kernel::selftest();
            dos::freecom::selftest();
            // Hora/fecha real desde RTC CMOS (despues del selftest para no romper contrato de Hito 2).
            let rtc = crate::drivers::rtc::read();
            dos::set_rtc_datetime(rtc.year, rtc.month, rtc.day, rtc.hour, rtc.minute, rtc.second);
            {
                let mut s = SerialPort::com1();
                let _ = core::fmt::Write::write_fmt(&mut s, format_args!("[OK] RTC: {:04}-{:02}-{:02} {:02}:{:02}:{:02}\n", rtc.year, rtc.month, rtc.day, rtc.hour, rtc.minute, rtc.second));
            }

            // 8. Hito 3: PIC/PIT, PS/2 y escritorio grafico Windows 11.
            if let Some(mut con) = dos::console_mut() {
                let cyan = win11_shell::Color::rgb(0x4C, 0xC2, 0xFF);
                let green = win11_shell::Color::rgb(0x9A, 0xD8, 0x6E);
                let white = win11_shell::Color::rgb(0xE6, 0xED, 0xF3);
                kprintln!(con, "");
                con.set_fg(cyan);
                kprintln!(con, "==========================================================================================");
                con.set_fg(white);
                kprintln!(con, "  HITO 3  ::  PIC/PIT + PS/2 + ESCRITORIO WINDOWS 11 (software rendering)");
                kprintln!(con, "==========================================================================================");

                arch::pic::init();
                arch::pic::set_masks(0xF8, 0xEF); // IRQ0 PIT, IRQ1 teclado, IRQ2 cascada, IRQ12 raton
                arch::pit::init();
                drivers::ps2::init();
                drivers::bga::detect_and_log();
                audio::init();
                {
                    use core::fmt::Write;
                    let mut s = crate::arch::serial::SerialPort::com1();
                    let _ = writeln!(s, "[OK] PS/2 8042: inicializacion limpia y mapa de teclado sincronizado");
                }
                // Drenar cualquier residuo antes de habilitar IRQs
                for _ in 0..200000u32 { core::hint::spin_loop(); }
                while drivers::ps2::pop_scancode().is_some() {}
                arch::idt::enable_interrupts();

                con.set_fg(green); kprint!(con, "[OK] "); con.set_fg(white);
                kprintln!(con, "PIC remapeado a 0x40/0x48 (sin colision con INT 21h).");
                con.set_fg(green); kprint!(con, "[OK] "); con.set_fg(white);
                kprintln!(con, "PIT canal 0 a 100 Hz activo.");
                con.set_fg(green); kprint!(con, "[OK] "); con.set_fg(white);
                kprintln!(con, "PS/2 teclado+raton inicializados (IRQ1/IRQ12).");
                con.set_fg(green); kprint!(con, "[OK] "); con.set_fg(white);
                kprintln!(con, "Interrupciones habilitadas (STI).");
                kprintln!(con, "");
                kprintln!(con, "HITO 3 INICIADO. Cambiando a escritorio grafico...");

                // Modo aislado djgpp_pm: selftest DHCP post-STI (IRQ0/PIT activos)
                if crate::boot::cmdline_has(b"mode=djgpp_pm") {
                    net::selftest::run_e1000_dhcp_test();
                }
            }

            // Asegurar carpetas del sistema
            let _ = dos::mkdir_cwd(b"RECYCLED");
            let _ = dos::mkdir_cwd(b"FDOS");

            // USB base (Rust): escaneo PCI + politica USBGuard.
            // Cargar politica desde C:\FDOS\USBGUARD.CNF si existe.
            let _ = dos::chdir_simple(b"FDOS");
            let mut ug=[0u8;256];
            if let Ok(n)=dos::read_file_cwd(b"USBGUARD.CNF", &mut ug) {
                usb::parse_usguard(&ug[..n]);
            }
            let _ = dos::chdir_simple(b"\\");
            usb::init();
            crate::storage::usb_msc::log_probe();
            // Selftest real USB-MSC bulk (si hay xhci+usb-storage)
            for c in usb::controllers().iter().flatten() { if c.prog_if==0x30 { unsafe { crate::storage::usb_msc::selftest_xhci_bulk(c); } } }
            {
                let mut s = SerialPort::com1();
                let _ = core::fmt::Write::write_fmt(&mut s, format_args!("[OK] USB base: {} controlador(es) PCI detectado(s).\n", usb::controller_count()));
                let mut sdevs = [storage::probe::PciDev{bus:0,dev:0,func:0,vendor:0,device:0,class:0,subclass:0,progif:0}; 8];
                let sn = storage::probe::scan_storage(&mut sdevs);
                let _ = core::fmt::Write::write_fmt(&mut s, format_args!("[OK] Storage PCI: {} controlador(es) detectado(s).\n", sn));

                // Storage DMA selftest (solo si hay controladores AHCI/NVMe/VirtIO presentes)
                unsafe { crate::storage::selftest::run(); }
                // Probe NIC PCI (clase 0x02) - solo diagnóstico
                let mut nic_count = 0u32;
                for bus in 0u8..=32 { for dev in 0u8..32 { for func in 0u8..8 {
                    let addr = (1u32<<31) | ((bus as u32)<<16) | ((dev as u32)<<11) | ((func as u32)<<8);
                    unsafe { arch::io::outl(0xCF8, addr); }
                    let id = unsafe { arch::io::inl(0xCFC) };
                    let vendor = (id & 0xFFFF) as u16;
                    if vendor == 0xFFFF { continue; }
                    unsafe { arch::io::outl(0xCF8, addr | 0x08); }
                    let classreg = unsafe { arch::io::inl(0xCFC) };
                    let class = ((classreg >> 24) & 0xFF) as u8;
                    if class == 0x02 {
                        let device = ((id>>16)&0xFFFF) as u16;
                        let kind = net::nic_detect::classify(vendor, device);
                        let _ = core::fmt::Write::write_fmt(&mut s, format_args!("[OK] NET PCI: {:04X}:{:04X} {:?} en {:02X}:{:02X}.{}\n", vendor, device, kind, bus, dev, func));
                        nic_count += 1;
                    }
                } } }
                let _ = core::fmt::Write::write_fmt(&mut s, format_args!("[OK] NET: {} NIC(s) PCI detectada(s).\n", nic_count));
                net::selftest::log_detected_nics();
                // NIC lista desde el arranque (el Store se abre sin esperar DHCP)
                if nic_count > 0 {
                    net::selftest::run_e1000_dhcp_test();
                    if crate::boot::cmdline_has(b"storetest=1") || crate::boot::cmdline_has(b"mode=djgpp_pm") {
                        net::store_selftest::run();
                    }
                }
            }

            // Modo aislado: intentar ejecutar LINKS.EXE via djgpp_pm (post-STI, post-FAT)
            if crate::boot::cmdline_has(b"mode=djgpp_pm") {
                crate::dos::djgpp_pm::loader::try_run_links();
            }

            // Pausa para que el log serie capture los marcadores.
            for _ in 0..2_000_000u32 { core::hint::spin_loop(); }

            let mut fb = match dos::take_console() {
                Some(c) => c.into_framebuffer(),
                None => halt_loop(),
            };
            // Señal visible antes de GUI
            fb.draw_text("L-SYSTEM DOS: iniciando GUI...", 16, 48, Color::rgb(0xE6,0xED,0xF3), Color::rgb(0x10,0x2A,0x44));
            ui::run(&mut fb);
        }
        Err(e) => {
            con.set_fg(yellow);
            kprintln!(con, "[!!] No se pudo montar FAT en el disco ATA: {}", e);
            // Fallback NTFS (solo lectura)
            if let Some(probe) = AtaDrive::probe_primary_master() {
                match fs::ntfs::Ntfs::mount(probe) {
                    Ok(mut ntfs) => {
                        let b = ntfs.boot();
                        con.set_fg(green); kprint!(con, "[OK] "); con.set_fg(white);
                        kprintln!(con, "NTFS detectado: {} B/sector, {} sect/cluster, MFT cluster {}, record {} B.",
                            b.bytes_per_sector, b.sectors_per_cluster, b.mft_cluster, b.mft_record_size);
                        let mut count = 0usize;
                        let _ = ntfs.for_each_root_entry(|name, is_dir, _id| {
                            if count < 12 {
                                let mut line = [b' '; 40];
                                let tag = if is_dir { b"<DIR>" } else { b"     " };
                                line[0..5].copy_from_slice(tag);
                                let n = core::cmp::min(name.len(), 30);
                                line[6..6+n].copy_from_slice(&name[..n]);
                                if let Ok(ss) = core::str::from_utf8(&line[..6+n]) { kprintln!(con, "  {}", ss); }
                            }
                            count += 1;
                        });
                        kprintln!(con, "  NTFS root entries (MFT scan): {}", count);
                        dos::int21::init_ntfs(ntfs);
                    }
                    Err(_) => { con.set_fg(cyan); kprintln!(con, "Hito 1 completado sin FAT; sistema detenido (HLT)."); con.reset_colors(); }
                }
            } else {
                con.set_fg(cyan);
                kprintln!(con, "Hito 1 completado sin FAT; sistema detenido (HLT).");
                con.reset_colors();
            }
        }
    }

    halt_loop();
}
