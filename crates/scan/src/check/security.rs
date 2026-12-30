use crate::finding::{Finding, Status};
use yncorkit_platform::Result;
use yncorkit_platform::security::{antivirus_is_weak, firewall_is_weak};

pub fn check() -> Result<Vec<Finding>> {
    let mut findings = Vec::new();
    if antivirus_is_weak()? {
        findings.push(Finding::current("antivirus_weak", Status::Manual, 1));
    }
    if firewall_is_weak()? {
        findings.push(Finding::current("firewall_off", Status::Manual, 2));
    }
    Ok(findings)
}
