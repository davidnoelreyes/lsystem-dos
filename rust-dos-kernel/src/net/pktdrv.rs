//! Packet Driver INT 60h (Crynwr) - esqueleto funcional/compilable.

#[derive(Clone, Copy, Debug, Default)]
pub struct PktState {
    pub installed: bool,
    pub handle: u16,
    pub class: u8,
    pub number: u16,
    pub iftype: u8,
    pub mac: [u8;6],
}

#[derive(Clone,Copy,Debug,Default)]
pub struct PktReceiver { pub handle:u16, pub class:u8, pub typ:u16, pub es:u16, pub di:u16, pub active:bool }

pub static mut PKT: PktState = PktState { installed:true, handle:1, class:1, number:0xFFFF, iftype:1, mac:[0x52,0x54,0x00,0x12,0x34,0x56] };

/// IP asignada por DHCP (None hasta que el NIC reciba OFFER/ACK).
pub static mut ACTIVE_IP: Option<[u8;4]> = None;

pub fn set_active_ip(ip:[u8;4]) { unsafe { ACTIVE_IP = Some(ip); } }

pub fn active_ip() -> Option<[u8;4]> {
    unsafe { ACTIVE_IP }
}
pub static mut RECEIVERS: [PktReceiver; 4] = [PktReceiver{handle:0,class:0,typ:0,es:0,di:0,active:false};4];

pub fn set_mac(mac:[u8;6]) { unsafe { PKT.mac = mac; } }

pub fn handle_int60(ah:u8, bx:u16) -> (u16, u16, bool) {
    // retorna (ax, dx/cx value, carry)
    unsafe {
        match ah {
            0x01 => (0x0001, 0, false), // driver_info
            0x02 => { // access_type: BX=handle/class info simplified, caller sets ES:DI in emu
                let h = PKT.handle; PKT.handle = PKT.handle.wrapping_add(1);
                for r in RECEIVERS.iter_mut() { if !r.active { r.active=true; r.handle=h; r.class=1; r.typ=bx; break; } }
                (h, 0, false)
            }
            0x03 => { // release_type
                for r in RECEIVERS.iter_mut() { if r.active && r.handle==bx { r.active=false; } }
                (0,0,false)
            }
            0x04 => { // send_pkt (handled in emu86 for DS:SI/CX)
                (0,0,false)
            }
            0x06 => (0,0,false), // get_address (MAC via set_mac/global)
            0x07 => (0,0,false), // get_statistics
            0x0A => (0,0,false), // get_multicast_list
            0x11 => (0,0,false), // get_driver_info
            0x14 => (1,0,false), // get rcv mode
            0x15 => (0,0,false), // set rcv mode
            0x18 => (0,0,false), // get parameters
            0x1A => (0,0,false), // as_send_pkt
            _ => { let _=bx; (0x00FF, 0, true) } // bad function
        }
    }
}

static mut ACTIVE: u8 = 0; // 0 none,1 e1000,2 rtl8139,3 virtio
static mut RTL: Option<super::rtl8139::Rtl8139> = None;
static mut VNET: Option<super::virtio_net::VirtioNet> = None;

pub unsafe fn set_active_e1000() { ACTIVE = 1; }
pub unsafe fn set_active_rtl8139(n: super::rtl8139::Rtl8139) { RTL = Some(n); ACTIVE = 2; }
pub unsafe fn set_active_virtio(n: super::virtio_net::VirtioNet) { VNET = Some(n); ACTIVE = 3; }
pub unsafe fn active_kind() -> u8 { ACTIVE }

pub unsafe fn send_frame_direct(frame:&[u8]) -> Result<(), &'static str> {
    match ACTIVE {
        1 => if let Some(nic) = super::e1000::global_mut() { nic.send_frame(frame) } else { Err("no e1000") },
        2 => if let Some(n) = RTL.as_mut() { n.send_frame(frame) } else { Err("no rtl8139") },
        3 => if let Some(n) = VNET.as_mut() { n.send_frame(frame) } else { Err("no virtio") },
        _ => Err("no nic"),
    }
}
pub unsafe fn poll_frame(out:&mut [u8]) -> Option<usize> {
    match ACTIVE {
        1 => if let Some(nic) = super::e1000::global_mut() { nic.poll_rx_frame(out) } else { None },
        2 => if let Some(n) = RTL.as_mut() { n.poll_rx_frame(out) } else { None },
        3 => if let Some(n) = VNET.as_mut() { n.poll_rx_frame(out) } else { None },
        _ => None,
    }
}

pub fn wattcp_cfg() -> &'static [u8] {
    b"my_ip = dhcp\nnetmask = 255.255.255.0\ngateway = 0.0.0.0\nnameserver = 8.8.8.8\n"
}
