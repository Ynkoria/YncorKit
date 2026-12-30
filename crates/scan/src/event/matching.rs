use crate::finding::{Finding, RecordAddress, Status};
use crate::period::Period;
use crate::rule::{self, Rule};
use super::resolved::Resolved;
use std::collections::HashMap;
use std::time::{Duration, SystemTime};
use yncorkit_platform::Private;
use yncorkit_platform::events::Record;

pub const UNRECOGNIZED: &str = "unrecognized";
const UNRECOGNIZED_ERROR_PRIORITY: u8 = 8;
const UNRECOGNIZED_WARNING_PRIORITY: u8 = 9;
const DAY: Duration = Duration::from_secs(24 * 60 * 60);

struct Group<'a> {
    rule: Option<Rule>,
    subject: String,
    first: &'a Record,
    count: usize,
    recent: usize,
}

pub fn is_in_range(channel: &str, record: &Record, period: Period, now: SystemTime) -> bool {
    let age = now.duration_since(record.time).unwrap_or_default();
    let within = |days: u32| age <= DAY * days;
    record.level > 3
        || period.days().is_none_or(within)
        || rule::candidates(channel, record).any(|rule| within(rule.days))
}

pub fn findings(
    channel: &'static str,
    records: &[Record],
    current: impl Fn(&Rule) -> Status,
) -> Vec<Finding> {
    let now = SystemTime::now();
    let mut groups: Vec<Group> = Vec::new();
    let mut slots = HashMap::new();
    let resolved = Resolved::new(channel, records);
    for record in records.iter().filter(|record| (1..=3).contains(&record.level)) {
        let rule = rule::find(channel, record);
        if rule.as_ref().is_some_and(|rule| resolved.contains(rule, record)) {
            continue;
        }
        let recent = usize::from(is_recent(rule.as_ref(), record, now));
        let subject = subject(rule.as_ref(), record);
        let key = (rule.as_ref().map(|rule| rule.name), subject.clone());
        let slot = *slots.entry(key).or_insert(groups.len());
        if slot == groups.len() {
            groups.push(Group { rule, subject, first: record, count: 0, recent: 0 });
        }
        groups[slot].count += 1;
        groups[slot].recent += recent;
    }
    groups
        .into_iter()
        .map(|group| finding(channel, group, &current))
        .collect()
}

fn is_recent(rule: Option<&Rule>, record: &Record, now: SystemTime) -> bool {
    let limit = rule.map_or(Period::RECENT, |rule| DAY * rule.days);
    now.duration_since(record.time)
        .map_or(true, |elapsed| elapsed <= limit)
}

fn rule_status(rule: &Rule, group: &Group, current: impl Fn(&Rule) -> Status) -> Status {
    if rule.status == Status::Hidden || group.count < rule.min_count {
        Status::Hidden
    } else if group.recent < rule.min_count {
        Status::Past
    } else {
        current(rule)
    }
}

fn subject(rule: Option<&Rule>, record: &Record) -> String {
    match rule {
        Some(rule) => rule.subject(record),
        None => format!("{} {}", record.source, record.event_id),
    }
}

fn finding(channel: &'static str, group: Group, current: impl Fn(&Rule) -> Status) -> Finding {
    let (name, status, priority) = match &group.rule {
        Some(rule) => {
            let status = rule_status(rule, &group, current);
            (rule.name, status, rule.priority)
        }
        None => {
            let status = if group.recent == 0 {
                Status::Past
            } else {
                Status::Unknown
            };
            let priority = if group.first.level <= 2 {
                UNRECOGNIZED_ERROR_PRIORITY
            } else {
                UNRECOGNIZED_WARNING_PRIORITY
            };
            (UNRECOGNIZED, status, priority)
        }
    };
    Finding {
        name: name.to_owned(),
        status,
        priority,
        subject: Private::new(group.subject),
        count: group.count,
        last_seen: Some(group.first.time),
        record: Some(RecordAddress {
            channel,
            source: Private::new(&group.first.source),
            event_id: group.first.event_id,
            record_id: group.first.record_id,
        }),
    }
}
