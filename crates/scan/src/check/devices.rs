use crate::finding::{Finding, Status};
use yncorkit_platform::device;

pub fn check() -> Vec<Finding> {
    let mut findings: Vec<Finding> = Vec::new();
    for problem in device::problems() {
        let Some((name, priority)) = kind(problem.code) else {
            continue;
        };
        let finding = Finding::current(name, Status::Manual, priority);
        let finding = finding.with_subject(format!("{} ({})", problem.name, problem.code));
        match findings.iter_mut().find(|known| known.name == name && known.subject == finding.subject) {
            Some(known) => known.count += 1,
            None => findings.push(finding),
        }
    }
    findings
}

fn kind(code: u32) -> Option<(&'static str, u8)> {
    match code {
        1 | 28 => Some(("device_driver_missing", 4)),
        3 | 10 | 18 | 19 | 31 | 32 | 37 | 39 | 40 | 41 | 50 => Some(("device_not_started", 3)),
        9 | 43 => Some(("device_stopped", 3)),
        14 | 21 | 38 | 42 | 44 | 54 => Some(("device_needs_restart", 5)),
        12 | 16 | 29 | 33..=36 => Some(("device_no_resources", 5)),
        48 | 52 => Some(("device_driver_refused", 4)),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn devices_turned_off_or_unplugged_are_not_problems() {
        assert!([0, 22, 24, 45, 46, 47, 51, 53].into_iter().all(|code| kind(code).is_none()));
    }

    #[test]
    fn every_kind_has_a_text() {
        for (name, _) in (0..64).filter_map(kind) {
            assert!(crate::problem_text("en", name).is_some(), "{name}");
        }
    }
}
