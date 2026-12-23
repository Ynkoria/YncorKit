use crate::Result;
use std::ptr::null_mut;
use std::time::{Duration, Instant};
use windows::Win32::NetworkManagement::Dns::{
    DNS_QUERY_BYPASS_CACHE, DNS_TYPE_A, DnsFree, DnsFreeRecordList, DnsQuery_W,
};
use windows::core::{BOOL, HSTRING};

#[link(name = "dnsapi", kind = "raw-dylib")]
unsafe extern "system" {
    fn DnsFlushResolverCache() -> BOOL;
}

pub fn clear_name_cache() -> Result<()> {
    unsafe { DnsFlushResolverCache() }.ok()
}

pub fn lookup_time(name: &str) -> Result<Duration> {
    let name = HSTRING::from(name);
    let mut records = null_mut();
    let start = Instant::now();
    let result = unsafe {
        DnsQuery_W(
            &name,
            DNS_TYPE_A,
            DNS_QUERY_BYPASS_CACHE,
            None,
            &mut records,
            None,
        )
    };
    let elapsed = start.elapsed();
    if !records.is_null() {
        unsafe { DnsFree(Some(records.cast()), DnsFreeRecordList) };
    }
    result.ok()?;
    Ok(elapsed)
}
