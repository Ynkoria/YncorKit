use std::time::{Duration, SystemTime};
use super::Translation;
use yncorkit_scan::time::{LocalTime, local};

const DAY: Duration = Duration::from_secs(24 * 60 * 60);

pub fn format_time(translation: &Translation, time: SystemTime) -> String {
    let now = SystemTime::now();
    let Some(event) = local(time) else {
        return String::new();
    };
    let hour = format!("{:02}:{:02}", event.hour, event.minute);
    if same_day(&event, local(now)) {
        format!("{} {hour}", translation.get("time.today"))
    } else if same_day(&event, local(now - DAY)) {
        format!("{} {hour}", translation.get("time.yesterday"))
    } else {
        format!("{} {hour}", written_date(translation, &event.date()))
    }
}

pub fn format_date(translation: &Translation, date: &str) -> String {
    let now = SystemTime::now();
    let is_day = |time| local(time).is_some_and(|time: LocalTime| time.date() == date);
    if is_day(now) {
        translation.get("time.today").to_string()
    } else if is_day(now - DAY) {
        translation.get("time.yesterday").to_string()
    } else {
        written_date(translation, date)
    }
}

fn written_date(translation: &Translation, date: &str) -> String {
    let mut parts = date.splitn(3, '-');
    let mut text = translation.get("time.date").to_string();
    for name in ["{year}", "{month}", "{day}"] {
        text = text.replace(name, parts.next().unwrap_or_default());
    }
    text
}

fn same_day(event: &LocalTime, other: Option<LocalTime>) -> bool {
    other.is_some_and(|other| (event.year, event.month, event.day) == (other.year, other.month, other.day))
}
