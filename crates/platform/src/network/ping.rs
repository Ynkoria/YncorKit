use crate::Result;
use std::net::Ipv4Addr;
use std::time::Duration;
use windows::Win32::NetworkManagement::IpHelper::{
    ICMP_ECHO_REPLY, IcmpCloseHandle, IcmpCreateFile, IcmpSendEcho,
};

const MESSAGE: [u8; 32] = [0; 32];
const TIME_LIMIT_MS: u32 = 1000;

#[repr(C)]
struct Reply {
    echo: ICMP_ECHO_REPLY,
    data: [u8; MESSAGE.len() + 8],
}

pub fn ping(address: Ipv4Addr) -> Result<Option<Duration>> {
    let handle = unsafe { IcmpCreateFile() }?;
    let mut reply = Reply {
        echo: ICMP_ECHO_REPLY::default(),
        data: [0; MESSAGE.len() + 8],
    };
    let count = unsafe {
        IcmpSendEcho(
            handle,
            u32::from_ne_bytes(address.octets()),
            MESSAGE.as_ptr().cast(),
            MESSAGE.len() as u16,
            None,
            (&raw mut reply).cast(),
            size_of::<Reply>() as u32,
            TIME_LIMIT_MS,
        )
    };
    unsafe { IcmpCloseHandle(handle) }?;
    let answered = count > 0 && reply.echo.Status == 0;
    Ok(answered.then(|| Duration::from_millis(reply.echo.RoundTripTime.into())))
}
