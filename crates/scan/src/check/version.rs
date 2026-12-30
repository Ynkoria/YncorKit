use crate::finding::{Finding, Status};
use yncorkit_platform::time;
use yncorkit_platform::version::{Version, version};

const LAST_WINDOWS_10: u32 = 21_999;
const WINDOWS_10_END: &str = "2025-10-14";
const WINDOWS_11_ENDS: [(u32, &str); 7] = [
    (22_000, "2023-10-10"),
    (22_621, "2024-10-08"),
    (22_631, "2025-11-11"),
    (26_100, "2026-10-13"),
    (26_200, "2027-10-12"),
    (26_300, "2028-10-10"),
    (28_000, "2028-03-14"),
];

pub fn check() -> Vec<Finding> {
    let version = version();
    if !is_unsupported(&version, &time::now().date()) {
        return Vec::new();
    }
    let finding = Finding::current("windows_unsupported", Status::Manual, 2);
    vec![finding.with_subject(format!("{} ({})", version.name, version.build))]
}

fn is_unsupported(version: &Version, today: &str) -> bool {
    let is_home_or_pro = ["Core", "Professional"].iter().any(|name| version.edition.starts_with(name));
    is_home_or_pro && end(version.build).is_some_and(|end| today > end)
}

fn end(build: u32) -> Option<&'static str> {
    if build <= LAST_WINDOWS_10 {
        return Some(WINDOWS_10_END);
    }
    WINDOWS_11_ENDS.into_iter().find(|(known, _)| *known == build).map(|(_, end)| end)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn is_old(edition: &str, build: u32, today: &str) -> bool {
        let version = Version { name: String::new(), edition: edition.to_owned(), build };
        is_unsupported(&version, today)
    }

    #[test]
    fn support_ends_the_day_after_the_last_update() {
        assert!(!is_old("Core", 26_100, "2026-10-13"));
        assert!(is_old("Core", 26_100, "2026-10-14"));
        assert!(is_old("Professional", 19_045, "2026-01-01"));
        assert!(!is_old("EnterpriseS", 19_044, "2026-01-01"));
        assert!(!is_old("Professional", 99_999, "2090-01-01"));
    }
}
