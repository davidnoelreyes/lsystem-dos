//! Detección de NICs PCI/ISA conocidas.
#[derive(Clone, Copy, Debug)]
pub enum NicKind { Ne2000, Pcnet, Rtl8139, E1000, E1000e, Intel3c509, Intel3c905, VirtioNet, Unknown }

#[derive(Clone, Copy, Debug)]
pub struct NicInfo {
    pub kind: NicKind,
    pub vendor: u16,
    pub device: u16,
    pub bus: u8,
    pub dev: u8,
    pub func: u8,
    pub irq: u8,
    pub io_base: u32,
    pub mmio_base: u64,
}

pub fn classify(vendor:u16, device:u16) -> NicKind {
    match (vendor, device) {
        (0x10EC, 0x8029) => NicKind::Ne2000,
        (0x1022, 0x2000) => NicKind::Pcnet,
        (0x10EC, 0x8139) => NicKind::Rtl8139,
        (0x8086, 0x100E) | (0x8086, 0x100F) => NicKind::E1000,
        (0x8086, 0x10D3) => NicKind::E1000e,
        (0x10B7, 0x9050) | (0x10B7, 0x9055) => NicKind::Intel3c905,
        (0x1AF4, 0x1000) | (0x1AF4, 0x1041) => NicKind::VirtioNet,
        _ => NicKind::Unknown,
    }
}
