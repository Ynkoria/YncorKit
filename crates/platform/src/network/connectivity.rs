use crate::Result;
use crate::com::ComSession;
use std::net::ToSocketAddrs;
use std::sync::mpsc;
use std::thread;
use std::time::Duration;
use windows::Win32::Networking::NetworkListManager::{INetworkListManager, NetworkListManager};
use windows::Win32::System::Com::{
    CLSCTX_ALL, COINIT_MULTITHREADED, CoCreateInstance,
};

const PROBE_ADDRESS: (&str, u16) = ("dns.msftncsi.com", 80);
const LOOKUP_LIMIT: Duration = Duration::from_secs(2);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Connectivity {
    Online,
    Offline,
    NameLookupFailed,
}

pub fn connectivity() -> Result<Connectivity> {
    if name_lookup_works() {
        return Ok(Connectivity::Online);
    }
    if on_network()? {
        Ok(Connectivity::NameLookupFailed)
    } else {
        Ok(Connectivity::Offline)
    }
}

fn name_lookup_works() -> bool {
    let (sender, receiver) = mpsc::channel();
    thread::spawn(move || {
        let _ = sender.send(PROBE_ADDRESS.to_socket_addrs().is_ok());
    });
    receiver.recv_timeout(LOOKUP_LIMIT).unwrap_or(false)
}

fn on_network() -> Result<bool> {
    let _session = ComSession::open(COINIT_MULTITHREADED);
    let manager: INetworkListManager =
        unsafe { CoCreateInstance(&NetworkListManager, None, CLSCTX_ALL) }?;
    Ok(unsafe { manager.IsConnected() }?.as_bool())
}
