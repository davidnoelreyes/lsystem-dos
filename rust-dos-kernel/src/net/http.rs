//! Minimal HTTP GET client over the active NetDevice (e1000/rtl8139/virtio)
//! - no_std, selftest use.
use core::fmt::Write;

static mut HTTP_PORT: u16 = 40200;

fn csum(mut sum: u32, data: &[u8]) -> u16 {
    let mut i = 0;
    while i + 1 < data.len() { sum += u16::from_be_bytes([data[i], data[i+1]]) as u32; i += 2; }
    if i < data.len() { sum += (data[i] as u32) << 8; }
    while (sum >> 16) != 0 { sum = (sum & 0xFFFF) + (sum >> 16); }
    !(sum as u16)
}

fn ip_checksum(h: &mut [u8]) { h[10]=0; h[11]=0; let c=csum(0,h); h[10]=(c>>8) as u8; h[11]=c as u8; }

fn tcp_checksum(src:[u8;4], dst:[u8;4], tcp:&[u8]) -> u16 {
    let mut sum: u32 = 0;
    sum += u16::from_be_bytes([src[0],src[1]]) as u32;
    sum += u16::from_be_bytes([src[2],src[3]]) as u32;
    sum += u16::from_be_bytes([dst[0],dst[1]]) as u32;
    sum += u16::from_be_bytes([dst[2],dst[3]]) as u32;
    sum += 6u32;
    sum += tcp.len() as u32;
    csum(sum, tcp)
}

pub fn http_get(ip:[u8;4], port:u16, path:&str, out:&mut [u8]) -> Option<usize> {
    // MAC/IP de la NIC activa (e1000 global o pktdrv). Usar la IP asignada por DHCP.
    let (our_mac, our_ip) = unsafe {
        if let Some(nic) = super::e1000::global_mut() {
            (nic.mac, super::pktdrv::active_ip().unwrap_or([10,0,2,15u8]))
        } else {
            let p = super::pktdrv::PKT;
            (p.mac, super::pktdrv::active_ip().unwrap_or([10,0,2,15u8]))
        }
    };
    // Enrutado: si el destino no esta en nuestra subred, se usa el gateway.
    let our_ip_chk = [10u8,0,2,15];
    let same_subnet = ip[0]==our_ip_chk[0] && ip[1]==our_ip_chk[1] && ip[2]==our_ip_chk[2];
    let neighbor = if same_subnet { ip } else { [10u8,0,2,2] }; // gateway slirp
    // ARP resolve del vecino (destino o gateway)
    let mut arp = [0u8;60];
    for i in 0..6 { arp[i]=0xFF; }
    arp[6..12].copy_from_slice(&our_mac); arp[12]=0x08; arp[13]=0x06;
    arp[14]=0x00; arp[15]=0x01; arp[16]=0x08; arp[17]=0x00; arp[18]=6; arp[19]=4;
    arp[20]=0x00; arp[21]=1;
    arp[22..28].copy_from_slice(&our_mac); arp[28..32].copy_from_slice(&our_ip); arp[38..42].copy_from_slice(&neighbor);
    let _ = unsafe { super::pktdrv::send_frame_direct(&arp) };
    let mut dst_mac = [0x52,0x55,0x0a,0x00,0x02,0x02]; // QEMU slirp default gateway mac fallback
    let mut rx=[0u8;1536];
    for _ in 0..300u32 { // ~3s con PIT 100Hz
        let got = unsafe { super::pktdrv::poll_frame(&mut rx) };
        if let Some(n)=got {
            if n>=42 && u16::from_be_bytes([rx[12],rx[13]])==0x0806 {
                dst_mac.copy_from_slice(&rx[6..12]); break;
            }
        }
        unsafe { core::arch::asm!("sti; hlt", options(nomem, nostack)); }
    }

    // puerto de origen: distinto en cada llamada (evita estado TCP compartido)
    let src_port: u16 = unsafe {
        let p = HTTP_PORT;
        HTTP_PORT = HTTP_PORT.wrapping_add(1);
        p
    };
    let mut seq: u32 = 0x12345678;
    let mut ack: u32 = 0;

    let mut send = |flags:u8, seqn:u32, ackn:u32, payload:&[u8]| {
        let mut frame=[0u8;1536];
        frame[0..6].copy_from_slice(&dst_mac); frame[6..12].copy_from_slice(&our_mac); frame[12..14].copy_from_slice(&0x0800u16.to_be_bytes());
        let iphl = 20usize; let tcphl=20usize; let tot = iphl+tcphl+payload.len();
        let ipf=&mut frame[14..14+iphl];
        ipf[0]=0x45; ipf[1]=0; ipf[2..4].copy_from_slice(&(tot as u16).to_be_bytes()); ipf[4..6].copy_from_slice(&0x1234u16.to_be_bytes()); ipf[6..8].copy_from_slice(&0x4000u16.to_be_bytes()); ipf[8]=64; ipf[9]=6;
        ipf[12..16].copy_from_slice(&our_ip); ipf[16..20].copy_from_slice(&ip); ip_checksum(ipf);
        let tf=&mut frame[14+iphl..14+iphl+tcphl+payload.len()];
        tf[0..2].copy_from_slice(&src_port.to_be_bytes()); tf[2..4].copy_from_slice(&port.to_be_bytes());
        tf[4..8].copy_from_slice(&seqn.to_be_bytes()); tf[8..12].copy_from_slice(&ackn.to_be_bytes());
        tf[12]=0x50; tf[13]=flags; tf[14..16].copy_from_slice(&1460u16.to_be_bytes()); tf[16..18].copy_from_slice(&0u16.to_be_bytes()); tf[18..20].copy_from_slice(&0u16.to_be_bytes());
        tf[20..20+payload.len()].copy_from_slice(payload);
        let c=tcp_checksum(our_ip, ip, &frame[14+iphl..14+iphl+tcphl+payload.len()]);
        let tf2=&mut frame[14+iphl..14+iphl+tcphl+payload.len()]; tf2[16]=(c>>8) as u8; tf2[17]=c as u8;
        let flen = if 14+tot < 60 { 60 } else { 14+tot };
        let _ = unsafe { super::pktdrv::send_frame_direct(&frame[..flen]) };
    };

    // SYN
    send(0x02, seq, 0, &[]);
    seq = seq.wrapping_add(1);
    // wait SYN-ACK
    let mut got_synack=false;
    for _ in 0..300u32 {
        if let Some(n)=unsafe { super::pktdrv::poll_frame(&mut rx) } {
            if n>=54 && u16::from_be_bytes([rx[12],rx[13]])==0x0800 && rx[23]==6 {
                let sport=u16::from_be_bytes([rx[34],rx[35]]); let dport=u16::from_be_bytes([rx[36],rx[37]]);
                let flags=rx[47];
                if sport==port && dport==src_port && (flags & 0x12)==0x12 {
                    ack = u32::from_be_bytes([rx[38],rx[39],rx[40],rx[41]]).wrapping_add(1);
                    got_synack=true; break;
                }
            }
        }
        unsafe { core::arch::asm!("sti; hlt", options(nomem, nostack)); }
    }
    if !got_synack { return None; }
    // ACK
    send(0x10, seq, ack, &[]);
    // GET
    let mut req=[0u8;256];
    let mut p=0usize;
    let head1=b"GET "; let head2=b" HTTP/1.0\r\nHost: 10.0.2.2\r\nConnection: close\r\n\r\n";
    for &b in head1.iter(){ req[p]=b; p+=1; }
    for &b in path.as_bytes().iter().take(180){ req[p]=b; p+=1; }
    for &b in head2.iter(){ req[p]=b; p+=1; }
    send(0x18, seq, ack, &req[..p]); seq = seq.wrapping_add(p as u32);

    let mut total=0usize;
    let mut idle: u32 = 0;
    let mut done = false;
    while !done && idle < 12000 {
        let mut got_any = false;
        while let Some(n)=unsafe { super::pktdrv::poll_frame(&mut rx) } {
            got_any = true;
            if n>=54 && u16::from_be_bytes([rx[12],rx[13]])==0x0800 && rx[23]==6 {
                let sport=u16::from_be_bytes([rx[34],rx[35]]); let dport=u16::from_be_bytes([rx[36],rx[37]]);
                if sport==port && dport==src_port {
                    let ihl=((rx[14]&0x0F) as usize)*4; let thl=(((rx[46]>>4)&0xF) as usize)*4;
                    let data_off=14+ihl+thl;
                    if n>data_off {
                        let data=&rx[data_off..n];
                        let can = core::cmp::min(data.len(), out.len().saturating_sub(total));
                        if can>0 { out[total..total+can].copy_from_slice(&data[..can]); total+=can; }
                    }
                    let flags=rx[47];
                    let rseq=u32::from_be_bytes([rx[38],rx[39],rx[40],rx[41]]);
                    let seg_len = n.saturating_sub(14+ihl+thl) as u32;
                    if seg_len>0 { ack = rseq.wrapping_add(seg_len); send(0x10, seq, ack, &[]); }
                    if (flags & 0x01)!=0 || (flags & 0x04)!=0 { done = true; break; }
                    if total >= out.len() { done = true; break; }
                }
            }
        }
        if done { break; }
        if got_any { idle = 0; continue; }
        idle += 1;
        unsafe { core::arch::asm!("sti; hlt", options(nomem, nostack)); }
    }
    // strip HTTP headers
    if total == 0 { return None; }
    let mut i=0; while i+3 < total { if out[i..i+4]==*b"\r\n\r\n" { return Some(copy_body(out, total, i+4)); } i+=1; }
    Some(total)
}

fn copy_body(buf:&mut [u8], total:usize, start:usize)->usize {
    let n = total.saturating_sub(start);
    buf.copy_within(start..start+n, 0);
    n
}
