use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;
use std::time::{Duration, SystemTime, UNIX_EPOCH};
use yncorkit_actions::{app_data, safe_file};
use yncorkit_platform::guard::NO_ANSWER;
use yncorkit_platform::journal;

const FILE_NAME: &str = "crash.toml";
const BAR_FILE_NAME: &str = "taskbar-crash.toml";
const BAD_ADDRESS: u32 = 0xC000_0005;
const FULL_STACK: u32 = 0xC000_00FD;
const FIRST_HASH: u32 = 0x811C_9DC5;
const HASH_STEP: u32 = 0x0100_0193;
const SHORT: Duration = Duration::from_secs(10 * 60);

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Crash {
    pub at: u64,
    pub code: u32,
    pub place: String,
    pub version: String,
    pub is_bar: bool,
    pub is_told: bool,
}

impl Crash {
    pub fn new(code: u32, place: String) -> Self {
        let at = SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_secs();
        let version = env!("CARGO_PKG_VERSION").to_owned();
        Self { at, code, place, version, is_bar: false, is_told: false }
    }

    pub fn last() -> Option<Self> {
        read(FILE_NAME)
    }

    pub fn newest() -> Option<Self> {
        let known = [Self::last(), read(BAR_FILE_NAME)];
        known.into_iter().flatten().max_by_key(|crash| crash.at)
    }

    pub fn of_bar(code: u32) -> Self {
        let place = journal::take_bar_crash().unwrap_or_default();
        Self { is_bar: true, is_told: true, ..Self::new(code, place) }
    }

    pub fn take() -> Option<Self> {
        let own = journal::take_crash();
        let known = Self::last().filter(|crash| !crash.is_told);
        let mut crash = known.or_else(|| own.map(|place| Self::new(0, place)))?;
        crash.is_told = true;
        crash.keep();
        Some(crash)
    }

    pub fn keep(&self) {
        let name = if self.is_bar { BAR_FILE_NAME } else { FILE_NAME };
        if let (Some(path), Ok(content)) = (path(name), toml::to_string(self)) {
            let _ = safe_file::write(&path, &content);
        }
    }

    pub fn time(&self) -> SystemTime {
        UNIX_EPOCH + Duration::from_secs(self.at)
    }

    pub fn is_soon_after(&self, other: &Self) -> bool {
        self.at.abs_diff(other.at) < SHORT.as_secs()
    }

    pub fn reason(&self) -> &'static str {
        if !self.place.is_empty() {
            return "crash.reason.stopped";
        }
        match self.code {
            BAD_ADDRESS => "crash.reason.memory",
            FULL_STACK => "crash.reason.stack",
            NO_ANSWER => "crash.reason.frozen",
            _ => "crash.reason.unknown",
        }
    }

    pub fn mark(&self) -> String {
        if self.place.is_empty() {
            return format!("YK-{:08X}", self.code);
        }
        let add = |hash: u32, byte: u8| (hash ^ u32::from(byte)).wrapping_mul(HASH_STEP);
        format!("YK-{:08X}", self.place.bytes().fold(FIRST_HASH, add))
    }
}

fn path(name: &str) -> Option<PathBuf> {
    Some(app_data().ok()?.join(name))
}

fn read(name: &str) -> Option<Crash> {
    toml::from_str(&fs::read_to_string(path(name)?).ok()?).ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_cause_is_named_only_when_it_is_known() {
        assert_eq!(Crash::new(0xC000_0409, String::new()).reason(), "crash.reason.unknown");
        assert_eq!(Crash::new(BAD_ADDRESS, String::new()).reason(), "crash.reason.memory");
        let stopped = Crash::new(0xC000_0409, "ui/src/a.rs:1".into());
        assert_eq!(stopped.reason(), "crash.reason.stopped");
    }

    #[test]
    fn a_crash_is_repeated_only_within_minutes() {
        let first = Crash { at: 1000, ..Crash::default() };
        assert!(Crash { at: 1300, ..Crash::default() }.is_soon_after(&first));
        assert!(!Crash { at: 4000, ..Crash::default() }.is_soon_after(&first));
    }

    #[test]
    fn a_crash_survives_being_written() {
        let crash = Crash::new(0xC000_0005, "a \"b\"".into());
        let written = toml::to_string(&crash).unwrap_or_default();
        assert_eq!(toml::from_str(&written).ok(), Some(crash));
    }
}
