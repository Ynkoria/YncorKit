use std::collections::BTreeMap;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Status {
    Fixable,
    Manual,
    Unknown,
    Hidden,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Text {
    pub title: String,
    pub description: String,
    pub steps: String,
    pub private: Option<String>,
}

#[derive(Clone, Debug)]
pub struct ProblemRule {
    pub channel: String,
    pub sources: Vec<String>,
    pub event_ids: Vec<u32>,
    pub days: u32,
    pub min_count: u32,
    pub status: Status,
    pub priority: u8,
    pub contains_any: Vec<String>,
    pub data: Option<(u32, Vec<String>, bool)>,
    pub group_by: Option<u32>,
    pub resolved_by: Option<(u32, u32)>,
    pub check_service: bool,
    pub store_name: bool,
}

#[derive(Clone, Debug)]
pub struct Problem {
    pub name: String,
    pub rule: Option<ProblemRule>,
    pub texts: BTreeMap<String, Text>,
}

impl Problem {
    pub fn is_general(&self) -> bool {
        self.rule.as_ref().is_none_or(|rule| rule.contains_any.is_empty() && rule.data.is_none())
    }
}
