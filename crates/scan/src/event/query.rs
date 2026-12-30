use crate::period::Period;
use crate::rule::{self, Rule};
use std::collections::BTreeSet;

const DAY_MS: u64 = 24 * 60 * 60 * 1000;
const IMPORTANT_LEVELS: &str = "(Level=1 or Level=2 or Level=3)";

const MAX_PARTS: usize = 16;

pub fn build(channel: &str, period: Period) -> Vec<String> {
    let mut longer = BTreeSet::new();
    let mut resolved = BTreeSet::new();
    let mut longest = None;
    for rule in rule::all().filter(|rule| rule.channel == channel) {
        let days = period.days().map(|days| days.max(rule.days));
        longest = longest.max(days);
        if days > period.days() {
            longer.insert(problem_filter(&rule, days));
        }
        resolved.extend(resolved_filter(&rule, days));
    }
    let mut parts = vec![important(period.days())];
    if longer.len() >= MAX_PARTS {
        parts = vec![important(longest)];
    } else {
        parts.extend(longer);
    }
    parts.extend(resolved);
    join(&parts)
}

pub fn known(channel: &str, period: Period) -> Vec<String> {
    let mut parts = BTreeSet::new();
    for rule in rule::all().filter(|rule| rule.channel == channel) {
        let days = period.days().map(|days| days.max(rule.days));
        parts.insert(problem_filter(&rule, days));
        parts.extend(resolved_filter(&rule, days));
    }
    join(&parts.into_iter().collect::<Vec<_>>())
}

fn problem_filter(rule: &Rule, days: Option<u32>) -> String {
    let event_ids = id_filter(rule.event_ids.iter());
    format!("({}{event_ids} and {IMPORTANT_LEVELS}{})", source_filter(rule), since(days))
}

fn resolved_filter(rule: &Rule, days: Option<u32>) -> Option<String> {
    let event_id = id_filter([rule.resolved_by.as_ref()?.event_id]);
    Some(format!("({}{event_id}{})", source_filter(rule), since(days)))
}

fn join(parts: &[String]) -> Vec<String> {
    parts.chunks(MAX_PARTS).map(|parts| format!("*[System[{}]]", parts.join(" or "))).collect()
}

fn important(days: Option<u32>) -> String {
    format!("({IMPORTANT_LEVELS}{})", since(days))
}

fn since(days: Option<u32>) -> String {
    days.map_or_else(String::new, |days| {
        let duration = u64::from(days) * DAY_MS;
        format!(" and TimeCreated[timediff(@SystemTime) <= {duration}]")
    })
}

fn source_filter(rule: &Rule) -> String {
    let names: Vec<_> = rule
        .sources
        .iter()
        .map(|name| format!("@Name='{name}'"))
        .collect();
    format!("Provider[{}]", names.join(" or "))
}

fn id_filter(event_ids: impl IntoIterator<Item = u32>) -> String {
    let list: Vec<_> = event_ids.into_iter().map(|no| format!("EventID={no}")).collect();
    if list.is_empty() {
        return String::new();
    }
    format!(" and ({})", list.join(" or "))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn long_queries_are_split() {
        let parts: Vec<_> = (0..40).map(|no| format!("(EventID={no})")).collect();
        let queries = join(&parts);
        assert_eq!(queries.len(), 3);
        assert!(queries.iter().all(|query| query.matches("EventID").count() <= MAX_PARTS));
        assert_eq!(join(&parts[..1]), ["*[System[(EventID=0)]]"]);
    }

    #[test]
    fn current_rules_need_one_query() {
        assert_eq!(build("System", Period::Week).len(), 1);
    }
}
