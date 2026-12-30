use serde::Deserialize;
use std::collections::BTreeMap;
use std::io;
use std::path::Path;
use yncorkit_database::{Problem, ProblemRule, Status, Text};

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Source {
    rule: Option<Rule>,
    text: BTreeMap<String, Texts>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Texts {
    title: String,
    description: String,
    steps: String,
    private: Option<String>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct DataFilter {
    index: u32,
    values: Vec<String>,
    equals: bool,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ResolvedBy {
    event_id: u32,
    index: u32,
}

#[derive(Clone, Copy, Deserialize)]
#[serde(rename_all = "snake_case")]
enum RuleStatus {
    Fixable,
    Manual,
    Unknown,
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
    min_count: u32,
    status: RuleStatus,
    priority: u8,
    #[serde(default)]
    contains_any: Vec<String>,
    data: Option<DataFilter>,
    group_by: Option<u32>,
    resolved_by: Option<ResolvedBy>,
    #[serde(default)]
    check_service: bool,
    #[serde(default)]
    store_name: bool,
}

pub fn problems(folder: &Path) -> io::Result<Vec<Problem>> {
    let read = |(name, content): (String, String)| match toml::from_str::<Source>(&content) {
        Ok(source) => Ok(source.into_problem(name)),
        Err(error) => Err(io::Error::other(format!("{name}: {error}"))),
    };
    crate::toml_files_in(folder)?.into_iter().map(read).collect()
}

pub fn embed_problems(folder: &str, output: &str) -> io::Result<()> {
    let folder = crate::project_folder(folder)?;
    let data = yncorkit_database::build(problems(&folder)?).map_err(io::Error::other)?;
    crate::write_file(output, &data)
}

impl Source {
    fn into_problem(self, name: String) -> Problem {
        let texts = self.text.into_iter().map(|(language, text)| {
            let Texts { title, description, steps, private } = text;
            (language, Text { title, description, steps, private })
        });
        Problem { name, rule: self.rule.map(ProblemRule::from), texts: texts.collect() }
    }
}

impl From<Rule> for ProblemRule {
    fn from(rule: Rule) -> Self {
        Self {
            channel: rule.channel,
            sources: rule.sources,
            event_ids: rule.event_ids,
            days: rule.days,
            min_count: rule.min_count,
            status: match rule.status {
                RuleStatus::Fixable => Status::Fixable,
                RuleStatus::Manual => Status::Manual,
                RuleStatus::Unknown => Status::Unknown,
                RuleStatus::Hidden => Status::Hidden,
            },
            priority: rule.priority,
            contains_any: rule.contains_any,
            data: rule.data.map(|data| (data.index, data.values, data.equals)),
            group_by: rule.group_by,
            resolved_by: rule.resolved_by.map(|resolved| (resolved.event_id, resolved.index)),
            check_service: rule.check_service,
            store_name: rule.store_name,
        }
    }
}
