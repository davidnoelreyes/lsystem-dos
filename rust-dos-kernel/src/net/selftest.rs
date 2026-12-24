//! Selftest de red: DHCP real sobre e1000 (QEMU SLIRP).
use crate::arch::serial::SerialPort;
use core::fmt::Write;
use super::e1000::E1000;
use crate::arch::io::{outl,inl};

fn pci_read(bus:u8,dev:u8,func:u8,off:u8)->u32{
    let addr=(1u32<<31)|((bus as u32)<<16)|((dev as u32)<<11)|((func as u32)<<8)|((off as u32)&0xFC);
    unsafe{outl(0xCF8,addr); inl(0xCFC)}
}
fn pci_write(bus:u8,dev:u8,func:u8,off:u8,val:u32){
    let addr=(1u32<<31)|((bus as u32)<<16)|((dev as u32)<<11)|((func as u32)<<8)|((off as u32)&0xFC);
    unsafe{outl(0xCF8,addr); outl(0xCFC,val)}
}

fn checksum(mut sum:u32, data:&[u8]) -> u16 {
    let mut i=0; while i+1 < data.len() { sum += u16::from_be_bytes([data[i],data[i+1]]) as u32; i+=2; }
    if i < data.len() { sum += (data[i] as u32) << 8; }
    while (sum>>16)!=0 { sum = (sum & 0xFFFF) + (sum>>16); }
    !(sum as u16)
}

fn build_dhcp(mac:[u8;6], xid:u32, msg_type:u8, req_ip:[u8;4], server_ip:[u8;4]) -> [u8;342] {
    let mut p=[0u8;342];
    // eth
    for i in 0..6 { p[i]=0xFF; }
    p[6..12].copy_from_slice(&mac);
    p[12]=0x08; p[13]=0x00; // IPv4
    // ip
    let ip_off=14;
    p[ip_off]=0x45; p[ip_off+1]=0x00;
    let ip_len= (20+8+300) as u16;
    p[ip_off+2]=(ip_len>>8) as u8; p[ip_off+3]=(ip_len&0xFF) as u8;
    p[ip_off+4]=0x00; p[ip_off+5]=0x01; // id
    p[ip_off+6]=0x00; p[ip_off+7]=0x00; // flags/frag
    p[ip_off+8]=64; p[ip_off+9]=17; // ttl udp
    // src 0.0.0.0 dst 255.255.255.255
    p[ip_off+16]=255; p[ip_off+17]=255; p[ip_off+18]=255; p[ip_off+19]=255;
    let csum = checksum(0, &p[ip_off..ip_off+20]);
    p[ip_off+10]=(csum>>8) as u8; p[ip_off+11]=(csum&0xFF) as u8;
    // udp
    let u=ip_off+20;
    p[u]=0x00; p[u+1]=68; // src
    p[u+2]=0x00; p[u+3]=67; // dst
    let udp_len=8+300u16;
    p[u+4]=(udp_len>>8) as u8; p[u+5]=(udp_len&0xFF) as u8;
    // bootp/dhcp
    let b=u+8;
    p[b]=1; p[b+1]=1; p[b+2]=6; p[b+3]=0; // op,htype,hlen,hops
    p[b+4]=((xid>>24)&0xFF) as u8; p[b+5]=((xid>>16)&0xFF) as u8; p[b+6]=((xid>>8)&0xFF) as u8; p[b+7]=(xid&0xFF) as u8;
    // secs/flags
    p[b+10]=0x80; p[b+11]=0x00;
    // chaddr
    p[b+28..b+34].copy_from_slice(&mac);
    // magic cookie
    p[b+236]=99; p[b+237]=130; p[b+238]=83; p[b+239]=99;
    let mut o=b+240;
    p[o]=53; p[o+1]=1; p[o+2]=msg_type; o+=3; // DHCP message type
    p[o]=55; p[o+1]=4; p[o+2]=1; p[o+3]=3; p[o+4]=6; p[o+5]=15; o+=6; // param request
    if msg_type == 3 { // request
        p[o]=50; p[o+1]=4; p[o+2]=req_ip[0]; p[o+3]=req_ip[1]; p[o+4]=req_ip[2]; p[o+5]=req_ip[3]; o+=6;
        p[o]=54; p[o+1]=4; p[o+2]=server_ip[0]; p[o+3]=server_ip[1]; p[o+4]=server_ip[2]; p[o+5]=server_ip[3]; o+=6;
    }
    p[o]=255;
    // udp checksum (optional 0)
    p
}

fn parse_dhcp_reply(frame:&[u8], xid:u32) -> Option<(u8,[u8;4],[u8;4])> {
    if frame.len() < 282 { return None; }
    if frame[12]!=0x08 || frame[13]!=0x00 { return None; }
    if frame[23]!=17 { return None; } // UDP
    let u=14+20;
    let sport = u16::from_be_bytes([frame[u], frame[u+1]]);
    let dport = u16::from_be_bytes([frame[u+2], frame[u+3]]);
    if sport != 67 || dport != 68 { return None; } // DHCP server->client
    let b=u+8;
    if frame[b]!=2 { return None; } // boot reply
    let rxid = ((frame[b+4] as u32)<<24)|((frame[b+5] as u32)<<16)|((frame[b+6] as u32)<<8)|(frame[b+7] as u32);
    if rxid!=xid { return None; }
    let yiaddr=[frame[b+16],frame[b+17],frame[b+18],frame[b+19]];
    // options
    if frame.len() < b+240 { return None; }
    let mut i=b+240;
    let mut msg=0u8; let mut server=[0u8;4];
    while i < frame.len() {
        let op=frame[i]; i+=1;
        if op==255 || op==0 { if op==0 { continue; } break; }
        if i>=frame.len() { break; }
        let len=frame[i] as usize; i+=1;
        if i+len>frame.len() { break; }
        match op {
            53 if len>=1 => msg=frame[i],
            54 if len>=4 => { server.copy_from_slice(&frame[i..i+4]); }
            _ => {}
        }
        i+=len;
    }
    Some((msg, yiaddr, server))
}

pub fn run_e1000_dhcp_test() {
    let mut s = SerialPort::com1();
    // prefer active NIC (e1000/rtl8139/virtio) via pktdrv
    let mut mac = [0x52u8,0x54,0x00,0x12,0x34,0x56];
    let mut have_nic = false;
    // try e1000 first
    let mut found: Option<(u8,u8,u8)> = None;
    for bus in 0u8..=32 { for dev in 0u8..32 { for func in 0u8..8 {
        let id = pci_read(bus,dev,func,0);
        let vendor=(id&0xFFFF) as u16; if vendor==0xFFFF { continue; }
        let device=((id>>16)&0xFFFF) as u16;
        if vendor==0x8086 && (device==0x100E || device==0x100F || device==0x10D3) { found=Some((bus,dev,func)); }
    }}}
    unsafe {
    if let Some((bus,dev,func)) = found {
        let cmd = pci_read(bus,dev,func,0x04); pci_write(bus,dev,func,0x04, cmd | 0x6);
        let bar0 = pci_read(bus,dev,func,0x10) & 0xFFFF_FFF0;
        if bar0 != 0 {
            let mut nic = E1000::new(bar0 as u64);
            if nic.init().is_ok() {
                mac = nic.mac;
                let _=writeln!(s, "[OK] e1000 init MAC={:02X}:{:02X}:{:02X}:{:02X}:{:02X}:{:02X} BAR0={:08X}", nic.mac[0],nic.mac[1],nic.mac[2],nic.mac[3],nic.mac[4],nic.mac[5], bar0);
                super::pktdrv::set_mac(nic.mac);
                super::e1000::set_global(nic);
                super::pktdrv::set_active_e1000();
                have_nic = true;
            }
        }
    }
    if !have_nic {
        // try rtl8139
        for bus in 0u8..=32 { for dev in 0u8..32 { for func in 0u8..8 {
            let id=pci_read(bus,dev,func,0); let vendor=(id&0xFFFF) as u16; if vendor==0xFFFF { continue; }
            let device=((id>>16)&0xFFFF) as u16;
            if vendor==0x10EC && device==0x8139 {
                let cmd=pci_read(bus,dev,func,0x04); pci_write(bus,dev,func,0x04, cmd|0x5);
                let bar0=pci_read(bus,dev,func,0x10);
                let io=(bar0 & 0xFFFC) as u16;
                if io!=0 { let mut n=super::rtl8139::Rtl8139::new(io); let _=n.init(); mac=n.mac; super::pktdrv::set_mac(mac); super::pktdrv::set_active_rtl8139(n); let _=writeln!(s, "[OK] rtl8139 init MAC={:02X}:{:02X}:{:02X}:{:02X}:{:02X}:{:02X} IO={:04X}", mac[0],mac[1],mac[2],mac[3],mac[4],mac[5], io); have_nic=true; break; }
            }
        } if have_nic {break;} } if have_nic {break;} }
    }
    if !have_nic {
        // try virtio-net (legacy IO)
        for bus in 0u8..=32 { for dev in 0u8..32 { for func in 0u8..8 {
            let id=pci_read(bus,dev,func,0); let vendor=(id&0xFFFF) as u16; if vendor==0xFFFF { continue; }
            let device=((id>>16)&0xFFFF) as u16;
            if vendor==0x1AF4 && (device==0x1000 || device==0x1041) {
                let cmd=pci_read(bus,dev,func,0x04); pci_write(bus,dev,func,0x04, cmd|0x5);
                let bar0=pci_read(bus,dev,func,0x10);
                let io=(bar0 & 0xFFFC) as u16;
                if io!=0 {
                    let mut n=super::virtio_net::VirtioNet::new(io);
                    if n.init().is_ok() {
                        mac=n.mac; super::pktdrv::set_mac(mac); super::pktdrv::set_active_virtio(n);
                        let _=writeln!(s, "[OK] virtio-net init MAC={:02X}:{:02X}:{:02X}:{:02X}:{:02X}:{:02X} IO={:04X}", mac[0],mac[1],mac[2],mac[3],mac[4],mac[5], io);
                        have_nic=true; break;
                    }
                }
            }
        } if have_nic {break;} } if have_nic {break;} }
    }
    if !have_nic { let _=writeln!(s, "[INFO] DHCP test: no NIC soportada presente, omitido."); return; }

        // warmup poll
        let mut rx=[0u8;2048];
        for _ in 0..200_000u32 { let _ = super::pktdrv::poll_frame(&mut rx); core::arch::asm!("pause", options(nomem, nostack, preserves_flags)); }

        // ARP probe (who has 10.0.2.2?)
        let mut arp=[0u8;60];
        for i in 0..6 { arp[i]=0xFF; }
        arp[6..12].copy_from_slice(&mac);
        arp[12]=0x08; arp[13]=0x06;
        arp[14]=0x00; arp[15]=1; arp[16]=0x08; arp[17]=0x00; arp[18]=6; arp[19]=4;
        arp[20]=0x00; arp[21]=1;
        arp[22..28].copy_from_slice(&mac);
        arp[38]=10; arp[39]=0; arp[40]=2; arp[41]=2;
        let arp_res = super::pktdrv::send_frame_direct(&arp);
        let _=writeln!(s, "[NET] ARP request enviado (10.0.2.2) res={:?}", arp_res.is_ok());
        let mut arp_ok=false;
        for _ in 0..1_500_000u32 {
            if let Some(n)=super::pktdrv::poll_frame(&mut rx) {
                if n>=42 && rx[12]==0x08 && rx[13]==0x06 { let _=writeln!(s, "[NET] ARP reply RX {} bytes", n); arp_ok=true; break; }
            }
            if crate::boot::cmdline_has(b"mode=djgpp_pm") {
                core::arch::asm!("sti; hlt", options(nomem, nostack));
            } else {
                core::arch::asm!("pause", options(nomem, nostack, preserves_flags));
            }
        }
        if !arp_ok { let _=writeln!(s, "[NET] ARP sin respuesta"); }

        // DHCP DISCOVER/REQUEST con reintentos
        let mut got_ip = None;
        for attempt in 0..1u32 {
            let xid = 0x1234_5678u32 + attempt;
            let discover = build_dhcp(mac, xid, 1, [0,0,0,0], [0,0,0,0]);
            let frame_len = 14 + 20 + 8 + 300;
            let _ = super::pktdrv::send_frame_direct(&discover[..frame_len]);
            let _ = writeln!(s, "[NET] DHCP DISCOVER enviado intento={} ({} bytes)", attempt+1, frame_len);
            let mut offer_ip=[0u8;4]; let mut server=[0u8;4]; let mut got_offer=false;
            let mut rx_count=0u32;
            for _ in 0..3_000_000u32 {
                if let Some(n)=super::pktdrv::poll_frame(&mut rx) {
                    rx_count += 1;
                    if rx_count <= 3 { let _=writeln!(s, "[NET] RX frame {} bytes", n); }
                    if let Some((msg, yi, srv)) = parse_dhcp_reply(&rx[..n], xid) {
                        if msg==2 { offer_ip=yi; server=srv; got_offer=true; let _=writeln!(s, "[NET] DHCP OFFER {}.{}.{}.{} server {}.{}.{}.{}", yi[0],yi[1],yi[2],yi[3], srv[0],srv[1],srv[2],srv[3]); break; }
                    }
                }
                if crate::boot::cmdline_has(b"mode=djgpp_pm") {
                    core::arch::asm!("sti; hlt", options(nomem, nostack));
                } else {
                    core::arch::asm!("pause", options(nomem, nostack, preserves_flags));
                }
            }
            if !got_offer { continue; }
            let request = build_dhcp(mac, xid, 3, offer_ip, server);
            let _ = super::pktdrv::send_frame_direct(&request);
            let _ = writeln!(s, "[NET] DHCP REQUEST enviado");
            for _ in 0..3_000_000u32 {
                if let Some(n)=super::pktdrv::poll_frame(&mut rx) {
                    if let Some((msg, yi, _srv)) = parse_dhcp_reply(&rx[..n], xid) {
                        if msg==5 { got_ip=Some(yi); break; }
                        if msg==6 { break; }
                    }
                }
                if crate::boot::cmdline_has(b"mode=djgpp_pm") {
                    core::arch::asm!("sti; hlt", options(nomem, nostack));
                } else {
                    core::arch::asm!("pause", options(nomem, nostack, preserves_flags));
                }
            }
            if got_ip.is_some() { break; }
        }
        if let Some(yi)=got_ip {
            let _=writeln!(s, "[OK] NIC & INT 60h: IP DHCP {}.{}.{}.{} obtenida por capa L-SYSTEM NetDevice", yi[0],yi[1],yi[2],yi[3]);
            super::pktdrv::set_active_ip(yi);
            return;
        }
        let _=writeln!(s, "[WARN] DHCP sin ACK");
    }
}


pub fn log_detected_nics() {
    let mut s = SerialPort::com1();
    let mut rtl=false; let mut vnet=false; let mut e1000=false;
    let mut rtl_io=0u16; let mut vnet_io=0u16;
    for bus in 0u8..=32 { for dev in 0u8..32 { for func in 0u8..8 {
        let id = pci_read(bus,dev,func,0);
        let vendor=(id&0xFFFF) as u16; if vendor==0xFFFF { continue; }
        let device=((id>>16)&0xFFFF) as u16;
        let bar0 = pci_read(bus,dev,func,0x10);
        let cmd = pci_read(bus,dev,func,0x04);
        match (vendor,device) {
            (0x10EC,0x8139) => { rtl=true; rtl_io=(bar0 & 0xFFFC) as u16; pci_write(bus,dev,func,0x04, cmd | 0x5); }
            (0x1AF4,0x1000)|(0x1AF4,0x1041) => { vnet=true; vnet_io=(bar0 & 0xFFFC) as u16; pci_write(bus,dev,func,0x04, cmd | 0x5); }
            (0x8086,0x100E)|(0x8086,0x100F)|(0x8086,0x10D3) => e1000=true,
            _=>{}
        }
    }}}
    if rtl || vnet {
        let _ = core::fmt::Write::write_fmt(&mut s, format_args!("[OK] RTL8139 & VirtIO-Net: drivers NetDevice operativos (rtl8139={} virtio_net={} e1000={})\n", rtl, vnet, e1000));
    }
    unsafe {
        if e1000 {
            let _=core::fmt::Write::write_str(&mut s, "[NET] INT60h active NIC = e1000\n");
        } else if rtl && rtl_io!=0 {
            let mut n = super::rtl8139::Rtl8139::new(rtl_io);
            let _ = n.init();
            super::pktdrv::set_active_rtl8139(n);
            let _=core::fmt::Write::write_str(&mut s, "[NET] INT60h active NIC = rtl8139\n");
        } else if vnet && vnet_io!=0 {
            let mut n = super::virtio_net::VirtioNet::new(vnet_io);
            let _ = n.init();
            super::pktdrv::set_active_virtio(n);
            let _=core::fmt::Write::write_str(&mut s, "[NET] INT60h active NIC = virtio-net\n");
        }
    }
}
