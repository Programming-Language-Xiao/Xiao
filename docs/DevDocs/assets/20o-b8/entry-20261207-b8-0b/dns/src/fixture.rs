use c_ares::{
    DnsCls, DnsFlags, DnsOpcode, DnsParseFlags, DnsRcode, DnsRecord, DnsRecordType, DnsRrKey,
    DnsSection,
};
use std::net::{IpAddr, Ipv4Addr, SocketAddr, UdpSocket};
use std::time::Duration;

pub fn bind() -> UdpSocket {
    let socket = UdpSocket::bind((Ipv4Addr::LOCALHOST, 0)).unwrap();
    socket
        .set_read_timeout(Some(Duration::from_secs(1)))
        .unwrap();
    socket
}

pub struct Query {
    wire: DnsRecord,
    peer: SocketAddr,
}

impl Query {
    pub fn read(socket: &UdpSocket, expected: DnsRecordType) -> Self {
        let mut buffer = [0; 4096];
        let (count, peer) = socket.recv_from(&mut buffer).unwrap();
        assert!(peer.ip().is_loopback());
        let wire = DnsRecord::parse(&buffer[..count], DnsParseFlags::empty()).unwrap();
        let (name, kind, class) = wire.query_get(0).unwrap();
        assert_eq!(name.trim_end_matches('.'), "fixture.test");
        assert_eq!(kind, expected);
        assert_eq!(class, DnsCls::IN);
        Self { wire, peer }
    }

    pub fn answer(&self, socket: &UdpSocket, addresses: &[IpAddr]) {
        let (name, kind, class) = self.wire.query_get(0).unwrap();
        let mut answer = DnsRecord::new(
            self.wire.id(),
            DnsFlags::QR | DnsFlags::AA | DnsFlags::RD | DnsFlags::RA,
            DnsOpcode::Query,
            DnsRcode::NoError,
        )
        .unwrap();
        answer.query_add(name, kind, class).unwrap();
        for address in addresses {
            match address {
                IpAddr::V4(ip) if kind == DnsRecordType::A => {
                    answer
                        .rr_add(DnsSection::Answer, name, kind, class, 0)
                        .unwrap()
                        .set_addr(DnsRrKey::A_ADDR, *ip)
                        .unwrap();
                }
                IpAddr::V6(ip) if kind == DnsRecordType::AAAA => {
                    answer
                        .rr_add(DnsSection::Answer, name, kind, class, 0)
                        .unwrap()
                        .set_addr6(DnsRrKey::AAAA_ADDR, *ip)
                        .unwrap();
                }
                _ => {}
            }
        }
        socket.send_to(&answer.write().unwrap(), self.peer).unwrap();
    }
}
