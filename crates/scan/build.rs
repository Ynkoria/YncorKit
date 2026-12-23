use serde::Deserialize;
use std::collections::BTreeMap;
use std::fmt::Write;
use std::io;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct DataFilter {
    index: usize,
    value: String,
    equals: bool,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ResolvedBy {
    event_id: u32,
    index: usize,
}

#[derive(Clone, Copy, Debug, Deserialize)]
#[serde(rename_all = "snake_case")]
enum Status {
    Fixable,
    Manual,
    Hidden,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Rule {
    channel: String,
    sources: Vec<String>,
    #[serde(default)]
    event_ids: Vec<u32>,
    days: u32,
    min_count: usize,
    status: Status,
    priority: u8,
    #[serde(default)]
    contains_any: Vec<String>,
    data: Option<DataFilter>,
    group_by: Option<usize>,
    resolved_by: Option<ResolvedBy>,
    #[serde(default)]
    check_service: bool,
    #[serde(default)]
    store_name: bool,
}

type Index = BTreeMap<(String, String, Option<u32>), Vec<usize>>;

fn main() -> io::Result<()> {
    let mut rules = Vec::new();
    for (name, content) in yncorkit_embed::toml_files("rules")? {
        let rule: Rule = toml::from_str(&content)
            .map_err(|error| io::Error::other(format!("{name}: {error}")))?;
        rules.push((name, rule));
    }
    rules.sort_by_key(|(_, rule)| rule.contains_any.is_empty() && rule.data.is_none());
    let code = rule_list(&rules) + &index_list(&index(&rules));
    yncorkit_embed::write_code("rules.rs", &code)
}

fn index(rules: &[(String, Rule)]) -> Index {
    let mut index = Index::new();
    for (position, (_, rule)) in rules.iter().enumerate() {
        let event_ids: Vec<_> = if rule.event_ids.is_empty() {
            vec![None]
        } else {
            rule.event_ids.iter().copied().map(Some).collect()
        };
        for source in &rule.sources {
            for event_id in &event_ids {
                let key = (rule.channel.clone(), source.to_ascii_lowercase(), *event_id);
                index.entry(key).or_default().push(position);
            }
        }
    }
    index
}

fn rule_list(rules: &[(String, Rule)]) -> String {
    let mut code = String::from("pub static RULES: &[Rule] = &[\n");
    for (name, rule) in rules {
        let data = rule.data.as_ref().map(|data| {
            let DataFilter { index, value, equals } = data;
            format!("DataFilter {{ index: {index}, value: {value:?}, equals: {equals} }}")
        });
        let resolved_by = rule.resolved_by.as_ref().map(|resolved_by| {
            let ResolvedBy { event_id, index } = resolved_by;
            format!("ResolvedBy {{ event_id: {event_id}, index: {index} }}")
        });
        let _ = writeln!(
            code,
            "    Rule {{ name: {name:?}, channel: {:?}, sources: &{:?}, event_ids: &{:?}, \
             days: {}, min_count: {}, status: Status::{:?}, priority: {}, contains_any: &{:?}, \
             data: {}, group_by: {:?}, resolved_by: {}, check_service: {}, store_name: {} }},",
            rule.channel,
            rule.sources,
            rule.event_ids,
            rule.days,
            rule.min_count,
            rule.status,
            rule.priority,
            rule.contains_any,
            optional(data),
            rule.group_by,
            optional(resolved_by),
            rule.check_service,
            rule.store_name,
        );
    }
    code + "];\n"
}

fn optional(value: Option<String>) -> String {
    value.map_or_else(|| "None".to_owned(), |value| format!("Some({value})"))
}

fn index_list(index: &Index) -> String {
    let mut code = String::from("static INDEX: &[Entry] = &[\n");
    for ((channel, source, event_id), rules) in index {
        let _ = writeln!(code, "    (({channel:?}, {source:?}, {event_id:?}), &{rules:?}),");
    }
    code + "];\n"
}
