use crate::finding::{Finding, Status};
use std::time::{Duration, SystemTime};
use super::matching::{UNRECOGNIZED, findings};
use yncorkit_platform::events::Record;

const SCM: &str = "Service Control Manager";
const UPDATE_CLIENT: &str = "Microsoft-Windows-WindowsUpdateClient";

fn record(source: &str, event_id: u32, hours_ago: u64, values: &[&str]) -> Record {
    Record {
        source: source.to_owned(),
        event_id,
        level: 2,
        time: SystemTime::now() - Duration::from_secs(hours_ago * 3600),
        record_id: 1,
        values: values.iter().map(|data| (*data).to_owned()).collect(),
    }
}

fn scan(channel: &'static str, records: &[Record], is_active: bool) -> Vec<Finding> {
    findings(channel, records, |rule| if is_active { rule.status } else { Status::Hidden })
}

#[test]
fn repeated_update_failure_is_one_finding() {
    let error = |hour| record(UPDATE_CLIENT, 20, hour, &["0x80070005", "KB1", "{a}", "1", "{b}"]);
    let result = scan("System", &[error(1), error(2), error(3)], true);
    assert_eq!(result.len(), 1);
    assert_eq!(result[0].name, "update_failed");
    assert_eq!((result[0].count, result[0].subject.reveal()), (3, "KB1"));
}

#[test]
fn later_installed_update_is_hidden() {
    let mut success = record(UPDATE_CLIENT, 19, 1, &["KB1", "{a}", "1", "{b}"]);
    success.level = 4;
    let error = record(UPDATE_CLIENT, 20, 5, &["0x80070005", "KB1", "{a}", "1", "{b}"]);
    assert!(scan("System", &[success, error], true).is_empty());
}

#[test]
fn error_code_selects_rule() {
    let name = |code| {
        let values = [code, "KB1", "{a}", "1", "{b}"];
        scan("System", &[record(UPDATE_CLIENT, 20, 1, &values)], true)[0].name.clone()
    };
    assert_eq!(name("0x800f081f"), "update_store");
    assert_eq!(name("0x80072ee2"), "update_connection");
    assert_eq!(name("0x80070005"), "update_failed");
}

#[test]
fn service_name_with_suffix_is_recognized() {
    let event = record(SCM, 7031, 1, &["Yazdırma Biriktiricisi", "1", "Spooler/4"]);
    let result = scan("System", std::slice::from_ref(&event), true);
    assert_eq!(result[0].name, "print_service");
    assert_eq!(result[0].status, Status::Fixable);
    assert_eq!(scan("System", &[event], false)[0].status, Status::Hidden);
}

#[test]
fn single_program_crash_is_hidden() {
    let crash = |name| record("Application Error", 1000, 1, &[name]);
    let one = scan("Application", &[crash("game.exe")], true);
    assert_eq!(one[0].status, Status::Hidden);
    let uc = scan("Application", &[crash("a.exe"), crash("a.exe"), crash("a.exe")], true);
    assert_eq!((uc[0].status, uc[0].count), (Status::Manual, 3));
}

#[test]
fn blue_screen_differs_from_power_loss() {
    let power = |code| record("Microsoft-Windows-Kernel-Power", 41, 1, &[code]);
    assert_eq!(scan("System", &[power("0")], true)[0].name, "power_loss");
    assert_eq!(scan("System", &[power("209")], true)[0].name, "blue_screen_driver");
    assert_eq!(scan("System", &[power("4242")], true)[0].name, "blue_screen");
}

#[test]
fn healthy_volume_notice_is_ignored() {
    let mut metadata = record("Microsoft-Windows-Ntfs", 98, 1, &["C:"]);
    metadata.level = 4;
    assert!(scan("System", &[metadata], true).is_empty());
}

#[test]
fn record_without_rule_is_unrecognized() {
    let result = scan("System", &[record("Unknown Source", 36, 1, &[])], true);
    assert_eq!((result[0].name.as_str(), result[0].status), (UNRECOGNIZED, Status::Unknown));
}

#[test]
fn store_app_shows_short_name() {
    let values = [
        "0x80073d02",
        "9NKSQGP7F2NH-5319275A.WhatsAppDesktop",
        "{a}",
        "1",
        "{855E8A7C-ECB4-4CA3-B045-1DFA50104289}",
    ];
    let error = record(UPDATE_CLIENT, 20, 1, &values);
    let result = scan("System", &[error.clone(), error.clone(), error], true);
    assert_eq!(result[0].name, "store_update");
    assert_eq!(result[0].subject.reveal(), "WhatsAppDesktop");
}

#[test]
fn old_problem_is_past_until_it_repeats() {
    let crash = |hours| record("Application Error", 1000, hours, &["a.exe"]);
    let old = [crash(1000), crash(1001), crash(1002)];
    assert_eq!(scan("Application", &old, true)[0].status, Status::Past);
    let once_more = [crash(1), crash(1000), crash(1001)];
    assert_eq!(scan("Application", &once_more, true)[0].status, Status::Past);
    let current = [crash(1), crash(2), crash(3), crash(1000)];
    let result = scan("Application", &current, true);
    assert_eq!((result[0].status, result[0].count), (Status::Manual, 4));
}

#[test]
fn old_unrecognized_record_is_past() {
    let result = scan("System", &[record("Unknown Source", 36, 1000, &[])], true);
    assert_eq!(result[0].status, Status::Past);
}
