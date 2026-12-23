use crate::finding::Status;
use std::cmp::Ordering;
use yncorkit_platform::events::Record;

include!(concat!(env!("OUT_DIR"), "/rules.rs"));

type Entry = ((&'static str, &'static str, Option<u32>), &'static [usize]);

pub struct DataFilter {
    pub index: usize,
    pub value: &'static str,
    pub equals: bool,
}

pub struct ResolvedBy {
    pub event_id: u32,
    pub index: usize,
}

pub struct Rule {
    pub name: &'static str,
    pub channel: &'static str,
    pub sources: &'static [&'static str],
    pub event_ids: &'static [u32],
    pub days: u32,
    pub min_count: usize,
    pub status: Status,
    pub priority: u8,
    pub contains_any: &'static [&'static str],
    pub data: Option<DataFilter>,
    pub group_by: Option<usize>,
    pub resolved_by: Option<ResolvedBy>,
    pub check_service: bool,
    pub store_name: bool,
}

pub fn find(channel: &str, record: &Record) -> Option<&'static Rule> {
    positions(channel, record)
        .filter(|position| RULES[*position].matches(record))
        .min()
        .map(|position| &RULES[position])
}

pub fn candidates(channel: &str, record: &Record) -> impl Iterator<Item = &'static Rule> {
    positions(channel, record).map(|position| &RULES[position])
}

fn positions(channel: &str, record: &Record) -> impl Iterator<Item = usize> {
    [Some(record.event_id), None].into_iter().flat_map(move |event_id| {
        INDEX
            .binary_search_by(|(key, _)| compare(key, channel, &record.source, event_id))
            .map_or(&[][..], |slot| INDEX[slot].1)
            .iter()
            .copied()
    })
}

fn compare(
    key: &(&str, &str, Option<u32>),
    channel: &str,
    source: &str,
    event_id: Option<u32>,
) -> Ordering {
    let source = source.bytes().map(|letter| letter.to_ascii_lowercase());
    key.0
        .cmp(channel)
        .then_with(|| key.1.bytes().cmp(source))
        .then_with(|| key.2.cmp(&event_id))
}

impl Rule {
    fn has_source(&self, source: &str) -> bool {
        self.sources.iter().any(|name| name.eq_ignore_ascii_case(source))
    }

    fn matches(&self, record: &Record) -> bool {
        (1..=3).contains(&record.level)
            && (self.contains_any.is_empty() || self.contains(&record.values))
            && self.data.as_ref().is_none_or(|condition| {
                let value = record.values.get(condition.index);
                value.is_some_and(|value| (*value == condition.value) == condition.equals)
            })
    }

    fn contains(&self, values: &[String]) -> bool {
        values.iter().any(|data| {
            let prefix = data.split('/').next().unwrap_or_default();
            self.contains_any.iter().any(|wanted| wanted.eq_ignore_ascii_case(prefix))
        })
    }

    pub fn subject(&self, record: &Record) -> String {
        let value = self.group_by.and_then(|index| record.values.get(index));
        let value = value.map(String::as_str).unwrap_or_default();
        let name = if self.store_name {
            value.rsplit(['.', '-']).next().unwrap_or(value)
        } else {
            value
        };
        name.to_owned()
    }

    pub fn was_resolved(&self, failed_record: &Record, records: &[Record]) -> bool {
        let Some(resolved_by) = &self.resolved_by else {
            return false;
        };
        let subject = self.group_by.and_then(|index| failed_record.values.get(index));
        records.iter().any(|record| {
            record.event_id == resolved_by.event_id
                && self.has_source(&record.source)
                && record.time > failed_record.time
                && record.values.get(resolved_by.index) == subject
        })
    }
}

pub fn names() -> impl Iterator<Item = (&'static str, Status)> {
    RULES.iter().map(|rule| (rule.name, rule.status))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::SystemTime;

    #[test]
    fn index_finds_every_rule() {
        for rule in RULES {
            for source in rule.sources {
                let record = Record {
                    source: source.to_uppercase(),
                    event_id: rule.event_ids.first().copied().unwrap_or(1),
                    level: 2,
                    time: SystemTime::UNIX_EPOCH,
                    record_id: 1,
                    values: Vec::new(),
                };
                let found = candidates(rule.channel, &record).any(|found| found.name == rule.name);
                assert!(found, "{}", rule.name);
            }
        }
    }
}
