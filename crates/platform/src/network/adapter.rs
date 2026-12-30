use crate::Result;
use std::net::Ipv4Addr;
use windows::Win32::NetworkManagement::IpHelper::{
    GetBestRoute2, GetIfEntry2, IF_TYPE_ETHERNET_CSMACD, IF_TYPE_IEEE80211, IF_TYPE_PPP,
    IF_TYPE_PROP_VIRTUAL, IF_TYPE_TUNNEL, MIB_IF_ROW2, MIB_IPFORWARD_ROW2,
};
use windows::Win32::Networking::WinSock::{AF_INET, SOCKADDR_INET};

const PUBLIC_ADDRESS: Ipv4Addr = Ipv4Addr::new(1, 1, 1, 1);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AdapterKind {
    Cable,
    Wifi,
    Tunnel,
    Other,
}

#[derive(Clone, Copy, Debug)]
pub struct Adapter {
    pub kind: AdapterKind,
    pub bits_per_second: u64,
    pub gateway: Option<Ipv4Addr>,
    index: u32,
}

#[derive(Clone, Copy, Debug)]
pub struct Traffic {
    pub received: u64,
    pub sent: u64,
}

impl Adapter {
    pub fn active() -> Result<Self> {
        let mut route = MIB_IPFORWARD_ROW2::default();
        let mut source = SOCKADDR_INET::default();
        let target = socket_address(PUBLIC_ADDRESS);
        unsafe { GetBestRoute2(None, 0, None, &target, 0, &mut route, &mut source) }.ok()?;
        let entry = entry(route.InterfaceIndex)?;
        let next_hop = unsafe { route.NextHop.Ipv4.sin_addr.S_un.S_addr };
        let gateway = Ipv4Addr::from(next_hop.to_ne_bytes());
        Ok(Self {
            kind: kind(entry.Type),
            bits_per_second: entry.ReceiveLinkSpeed.min(entry.TransmitLinkSpeed),
            gateway: (!gateway.is_unspecified()).then_some(gateway),
            index: route.InterfaceIndex,
        })
    }

    pub fn transferred_bytes(&self) -> Result<u64> {
        let traffic = self.traffic()?;
        Ok(traffic.received + traffic.sent)
    }

    pub fn traffic(&self) -> Result<Traffic> {
        let entry = entry(self.index)?;
        Ok(Traffic { received: entry.InOctets, sent: entry.OutOctets })
    }

    pub fn is_same(&self, other: &Self) -> bool {
        self.index == other.index
    }
}

fn entry(index: u32) -> Result<MIB_IF_ROW2> {
    let mut entry = MIB_IF_ROW2 {
        InterfaceIndex: index,
        ..Default::default()
    };
    unsafe { GetIfEntry2(&mut entry) }.ok()?;
    Ok(entry)
}

fn kind(code: u32) -> AdapterKind {
    match code {
        IF_TYPE_ETHERNET_CSMACD => AdapterKind::Cable,
        IF_TYPE_IEEE80211 => AdapterKind::Wifi,
        IF_TYPE_PPP | IF_TYPE_PROP_VIRTUAL | IF_TYPE_TUNNEL => AdapterKind::Tunnel,
        _ => AdapterKind::Other,
    }
}

fn socket_address(address: Ipv4Addr) -> SOCKADDR_INET {
    let mut socket = SOCKADDR_INET::default();
    socket.Ipv4.sin_family = AF_INET;
    socket.Ipv4.sin_addr.S_un.S_addr = u32::from_ne_bytes(address.octets());
    socket
}
