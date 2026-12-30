use crate::database::database;
use crate::finding::Status;
use std::ops::Deref;
use yncorkit_platform::events::Record;

pub struct Rule {
    pub status: Status,
    content: yncorkit_database::Rule<'static>,
}

impl Deref for Rule {
    type Target = yncorkit_database::Rule<'static>;

    fn deref(&self) -> &Self::Target {
        &self.content
    }
}

impl From<yncorkit_database::Rule<'static>> for Rule {
    fn from(content: yncorkit_database::Rule<'static>) -> Self {
        Self { status: content.status.into(), content }
    }
}

pub fn all() -> impl Iterator<Item = Rule> {
    database().rules().map(Rule::from)
}

pub fn find(channel: &str, record: &Record) -> Option<Rule> {
    candidates(channel, record).filter(|rule| rule.matches(record)).min_by_key(|rule| rule.position)
}

pub fn candidates(channel: &str, record: &Record) -> impl Iterator<Item = Rule> {
    let found = database().candidates(channel, &record.source, record.event_id).map(Rule::from);
    found.filter(move |rule| rule.channel == channel && rule.has_source(&record.source))
}

impl Rule {
    pub fn has_source(&self, source: &str) -> bool {
        self.sources.iter().any(|name| name.eq_ignore_ascii_case(source))
    }

    fn matches(&self, record: &Record) -> bool {
        (1..=3).contains(&record.level)
            && (self.contains_any.is_empty() || self.contains(&record.values))
            && self.data.as_ref().is_none_or(|condition| {
                let value = record.values.get(condition.index);
                let is_wanted = |value: &String| condition.values.iter().any(|wanted| wanted.eq_ignore_ascii_case(value));
                value.is_some_and(|value| is_wanted(value) == condition.equals)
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
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::SystemTime;

    #[test]
    fn index_finds_every_rule() {
        assert!(all().count() > 20);
        for rule in all() {
            for source in rule.sources.iter() {
                let record = Record {
                    source: source.to_uppercase(),
                    event_id: rule.event_ids.iter().next().unwrap_or(1),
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

    fn example_values(rule: &Rule, wanted: Option<&str>) -> Vec<String> {
        let mut values = vec!["example".to_owned(); 12];
        if let Some(data) = rule.data.as_ref().filter(|data| data.equals) {
            values[data.index] = data.values.iter().next().unwrap_or_default().to_owned();
        }
        values.extend(wanted.map(str::to_owned));
        values
    }

    #[test]
    fn no_rule_hides_another() {
        for rule in all() {
            let wanted: Vec<_> = rule.contains_any.iter().map(Some).collect();
            let wanted = if wanted.is_empty() { vec![None] } else { wanted };
            for (source, event_id) in rule.sources.iter().flat_map(|source| rule.event_ids.iter().map(move |id| (source, id))) {
                for wanted in &wanted {
                    let record = Record {
                        source: source.to_owned(),
                        event_id,
                        level: 2,
                        time: SystemTime::UNIX_EPOCH,
                        record_id: 1,
                        values: example_values(&rule, *wanted),
                    };
                    let found = find(rule.channel, &record).map(|found| found.name);
                    assert_eq!(found, Some(rule.name), "{source} {event_id} {wanted:?}");
                }
            }
        }
    }
}
