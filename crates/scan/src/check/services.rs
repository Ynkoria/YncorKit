use crate::finding::{Finding, Status};
use yncorkit_platform::service;

const REQUIRED: [&str; 5] = ["Spooler", "wuauserv", "Dhcp", "Dnscache", "Audiosrv"];

pub fn check() -> Vec<Finding> {
    REQUIRED
        .into_iter()
        .filter(|name| service::status(name).is_ok_and(|status| status.disabled))
        .map(|name| Finding::current("service_disabled", Status::Manual, 4).with_subject(name))
        .collect()
}
