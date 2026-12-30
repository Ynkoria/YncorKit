use crate::finding::{Finding, Status};
use yncorkit_platform::disk::{disk_space, fixed_drives, windows_drive};
use yncorkit_platform::{Result, restart};

const GIB: u64 = 1 << 30;
const MIN_FREE_SPACE: u64 = 10 * GIB;
const MIN_FREE_ON_OTHERS: u64 = 5 * GIB;
const SMALL_DRIVE: u64 = 50 * GIB;

pub fn check() -> Result<Vec<Finding>> {
    let mut findings = Vec::new();
    let drive = windows_drive();
    let free = disk_space(&drive)?.free;
    if free < MIN_FREE_SPACE {
        let subject = format!("{drive} {:.1} GB", free as f64 / GIB as f64);
        findings.push(Finding::current("disk_full", Status::Manual, 2).with_subject(subject));
    }
    for other in fixed_drives().into_iter().filter(|other| !other.eq_ignore_ascii_case(&drive)) {
        let space = disk_space(&other).ok();
        if let Some(space) = space.filter(|space| space.total > SMALL_DRIVE && space.free < MIN_FREE_ON_OTHERS) {
            let subject = format!("{other} {:.1} GB", space.free as f64 / GIB as f64);
            findings.push(Finding::current("other_disk_full", Status::Manual, 5).with_subject(subject));
        }
    }
    if restart::restart_pending() {
        findings.push(Finding::current("restart_pending", Status::Manual, 4));
    }
    Ok(findings)
}
