use std::thread;
use std::time::Duration;
use yncorkit_platform::Result;
use yncorkit_platform::network::{
    Adapter, AdapterKind, ProxySettings, lookup_time, ping, wifi,
};

const WEAK_SIGNAL_PERCENT: u32 = 50;
const SLOW_CABLE_BITS: u64 = 100_000_000;
const SLOW_LOOKUP: Duration = Duration::from_millis(150);
const SLOW_ROUTER: Duration = Duration::from_millis(20);
const BUSY_BITS: u64 = 5_000_000;
const TRAFFIC_WINDOW: Duration = Duration::from_secs(1);
const PING_COUNT: usize = 5;
const LOOKUP_NAMES: [&str; 3] = ["www.microsoft.com", "www.wikipedia.org", "github.com"];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Cause {
    WeakWifi { percent: u32 },
    SlowWifiBand,
    SlowCable { megabits: u64 },
    Vpn,
    Proxy,
    SlowNameLookup { milliseconds: u128 },
    SlowRouter { milliseconds: u128 },
    BusyNetwork { megabits: u64 },
}

impl Cause {
    pub fn name(self) -> &'static str {
        match self {
            Self::WeakWifi { .. } => "weak_wifi",
            Self::SlowWifiBand => "slow_wifi_band",
            Self::SlowCable { .. } => "slow_cable",
            Self::Vpn => "vpn",
            Self::Proxy => "proxy",
            Self::SlowNameLookup { .. } => "slow_name_lookup",
            Self::SlowRouter { .. } => "slow_router",
            Self::BusyNetwork { .. } => "busy_network",
        }
    }

    pub fn value(self) -> String {
        match self {
            Self::WeakWifi { percent } => percent.to_string(),
            Self::SlowCable { megabits } | Self::BusyNetwork { megabits } => megabits.to_string(),
            Self::SlowNameLookup { milliseconds } | Self::SlowRouter { milliseconds } => {
                milliseconds.to_string()
            }
            Self::SlowWifiBand | Self::Vpn | Self::Proxy => String::new(),
        }
    }
}

pub fn find_causes() -> Vec<Cause> {
    thread::scope(|scope| {
        let lookup = scope.spawn(slow_name_lookup);
        let connection = scope.spawn(connection_causes);
        let proxy = ProxySettings::read().is_ok_and(|settings| settings.is_active());
        let mut causes = connection.join().ok().and_then(Result::ok).unwrap_or_default();
        causes.extend(proxy.then_some(Cause::Proxy));
        causes.extend(lookup.join().ok().flatten());
        causes
    })
}

fn connection_causes() -> Result<Vec<Cause>> {
    let adapter = Adapter::active()?;
    let mut causes = Vec::new();
    match adapter.kind {
        AdapterKind::Cable => causes.extend(slow_cable(adapter.bits_per_second)),
        AdapterKind::Wifi => causes.extend(wifi_causes()),
        AdapterKind::Tunnel => causes.push(Cause::Vpn),
        AdapterKind::Other => {}
    }
    causes.extend(busy_network(&adapter));
    if adapter.kind != AdapterKind::Tunnel {
        causes.extend(slow_router(&adapter));
    }
    Ok(causes)
}

fn slow_cable(bits_per_second: u64) -> Option<Cause> {
    (1..=SLOW_CABLE_BITS)
        .contains(&bits_per_second)
        .then_some(Cause::SlowCable {
            megabits: bits_per_second / 1_000_000,
        })
}

fn wifi_causes() -> Vec<Cause> {
    let Ok(Some(wifi)) = wifi() else {
        return Vec::new();
    };
    let percent = wifi.signal_percent;
    let weak = (percent < WEAK_SIGNAL_PERCENT).then_some(Cause::WeakWifi { percent });
    let slow_band = wifi.slow_band.then_some(Cause::SlowWifiBand);
    weak.into_iter().chain(slow_band).collect()
}

fn busy_network(adapter: &Adapter) -> Option<Cause> {
    let before = adapter.transferred_bytes().ok()?;
    thread::sleep(TRAFFIC_WINDOW);
    let bits = adapter.transferred_bytes().ok()?.saturating_sub(before) * 8;
    (bits >= BUSY_BITS).then_some(Cause::BusyNetwork {
        megabits: bits / 1_000_000,
    })
}

fn slow_router(adapter: &Adapter) -> Option<Cause> {
    let gateway = adapter.gateway?;
    let times = (0..PING_COUNT)
        .filter_map(|_| ping(gateway).ok().flatten())
        .collect();
    median(times)
        .filter(|time| *time >= SLOW_ROUTER)
        .map(|time| Cause::SlowRouter {
            milliseconds: time.as_millis(),
        })
}

fn slow_name_lookup() -> Option<Cause> {
    let times = LOOKUP_NAMES
        .iter()
        .filter_map(|name| lookup_time(name).ok())
        .collect();
    median(times)
        .filter(|time| *time >= SLOW_LOOKUP)
        .map(|time| Cause::SlowNameLookup {
            milliseconds: time.as_millis(),
        })
}

fn median(mut times: Vec<Duration>) -> Option<Duration> {
    times.sort();
    times.get(times.len() / 2).copied()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_slow_cables_are_reported() {
        assert_eq!(slow_cable(100_000_000), Some(Cause::SlowCable { megabits: 100 }));
        assert_eq!(slow_cable(1_000_000_000), None);
        assert_eq!(slow_cable(0), None);
    }
}
