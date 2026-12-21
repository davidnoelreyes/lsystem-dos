//! AMD PCnet-PCI II (Am79C970A) - definiciones reales.
#[repr(C, packed)]
#[derive(Clone, Copy, Default)]
pub struct PcnetInitBlock {
    pub mode: u16,
    pub rlen_res: u8,
    pub tlen_res: u8,
    pub phys_addr: [u8;6],
    pub reserved: u16,
    pub ladr: [u32;2],
    pub rdra: u32,
    pub tdra: u32,
}

#[repr(C, packed)]
#[derive(Clone, Copy, Default)]
pub struct PcnetRxDesc { pub addr: u32, pub status: u16, pub length: u16, pub user: u32 }
#[repr(C, packed)]
#[derive(Clone, Copy, Default)]
pub struct PcnetTxDesc { pub addr: u32, pub status: u16, pub length: u16, pub user: u32 }

pub struct Pcnet { pub io:u16, pub mac:[u8;6], pub ready:bool }
impl Pcnet {
    pub fn new(io:u16) -> Self { Self{io, mac:[0;6], ready:false} }
    pub unsafe fn init(&mut self) -> Result<(), &'static str> { self.ready=false; Err("PCnet init pendiente") }
}
