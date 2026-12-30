use crate::rule::{self, Rule};
use std::collections::HashMap;
use std::time::SystemTime;
use yncorkit_platform::events::Record;

pub struct Resolved<'a>(HashMap<(usize, Option<&'a str>), SystemTime>);

impl<'a> Resolved<'a> {
    pub fn new(channel: &str, records: &'a [Record]) -> Self {
        let mut rules: HashMap<u32, Vec<(Rule, usize)>> = HashMap::new();
        for rule in rule::all().filter(|rule| rule.channel == channel) {
            if let Some((event_id, index)) = rule.resolved_by.as_ref().map(|by| (by.event_id, by.index)) {
                rules.entry(event_id).or_default().push((rule, index));
            }
        }
        let mut latest = HashMap::new();
        for record in records {
            let rules = rules.get(&record.event_id).into_iter().flatten();
            for (rule, index) in rules.filter(|(rule, _)| rule.has_source(&record.source)) {
                let key = (rule.position, record.values.get(*index).map(String::as_str));
                let time = latest.entry(key).or_insert(record.time);
                *time = record.time.max(*time);
            }
        }
        Self(latest)
    }

    pub fn contains(&self, rule: &Rule, failed_record: &Record) -> bool {
        let subject = rule.group_by.and_then(|index| failed_record.values.get(index));
        let time = self.0.get(&(rule.position, subject.map(String::as_str)));
        time.is_some_and(|time| *time > failed_record.time)
    }
}
