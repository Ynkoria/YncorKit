use std::cmp::Reverse;
use std::time::SystemTime;
use yncorkit_platform::Private;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Status {
    Fixable,
    Manual,
    Unknown,
    Past,
    Hidden,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RecordAddress {
    pub channel: &'static str,
    pub source: Private,
    pub event_id: u32,
    pub record_id: u64,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Finding {
    pub name: String,
    pub status: Status,
    pub priority: u8,
    pub subject: Private,
    pub count: usize,
    pub last_seen: Option<SystemTime>,
    pub record: Option<RecordAddress>,
}

impl Finding {
    pub fn current(name: &str, status: Status, priority: u8) -> Self {
        Self {
            name: name.to_owned(),
            status,
            priority,
            subject: Private::default(),
            count: 1,
            last_seen: None,
            record: None,
        }
    }

    pub fn with_subject(mut self, subject: impl Into<String>) -> Self {
        self.subject = Private::new(subject);
        self
    }
}

pub fn sort_findings(findings: &mut [Finding]) {
    findings.sort_by_key(|finding| (finding.priority, Reverse(finding.last_seen), Reverse(finding.count)));
}
