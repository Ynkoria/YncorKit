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

impl From<yncorkit_database::Status> for Status {
    fn from(status: yncorkit_database::Status) -> Self {
        match status {
            yncorkit_database::Status::Fixable => Self::Fixable,
            yncorkit_database::Status::Manual => Self::Manual,
            yncorkit_database::Status::Unknown => Self::Unknown,
            yncorkit_database::Status::Hidden => Self::Hidden,
        }
    }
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
    pub fn is_disk_problem(&self) -> bool {
        matches!(self.name.as_str(), "disk_failing" | "disk_bad_sector" | "file_system")
    }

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
