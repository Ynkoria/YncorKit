use crate::period::Period;
use crate::rule::{RULES, Rule};
use std::collections::BTreeSet;

const DAY_MS: u64 = 24 * 60 * 60 * 1000;
const IMPORTANT_LEVELS: &str = "(Level=1 or Level=2 or Level=3)";

const MAX_PARTS: usize = 16;

pub fn build(channel: &str, period: Period) -> String {
    let mut longer = BTreeSet::new();
    let mut resolved = BTreeSet::new();
    let mut longest = None;
    for rule in RULES.iter().filter(|rule| rule.channel == channel) {
        let days = period.days().map(|days| days.max(rule.days));
        longest = longest.max(days);
        if days > period.days() {
            let source = source_filter(rule);
            let event_ids = id_filter(rule.event_ids);
            longer.insert(format!("({source}{event_ids} and {IMPORTANT_LEVELS}{})", since(days)));
        }
        if let Some(resolved_by) = &rule.resolved_by {
            let source = source_filter(rule);
            let event_id = id_filter(&[resolved_by.event_id]);
            resolved.insert(format!("({source}{event_id}{})", since(days)));
        }
    }
    let mut parts = vec![important(period.days())];
    if longer.len() > MAX_PARTS {
        parts = vec![important(longest)];
    } else {
        parts.extend(longer);
    }
    parts.extend(resolved);
    format!("*[System[{}]]", parts.join(" or "))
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

fn id_filter(event_ids: &[u32]) -> String {
    if event_ids.is_empty() {
        return String::new();
    }
    let list: Vec<_> = event_ids.iter().map(|no| format!("EventID={no}")).collect();
    format!(" and ({})", list.join(" or "))
}
