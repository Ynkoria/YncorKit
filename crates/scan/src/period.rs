use serde::{Deserialize, Serialize};
use std::time::Duration;

const RECENT_DAYS: u32 = 7;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Period {
    #[default]
    Week,
    Month,
    All,
}

impl Period {
    pub const EVERY: [Self; 3] = [Self::Week, Self::Month, Self::All];
    pub const RECENT: Duration = Duration::from_secs(RECENT_DAYS as u64 * 24 * 60 * 60);

    pub fn name(self) -> &'static str {
        match self {
            Self::Week => "week",
            Self::Month => "month",
            Self::All => "all",
        }
    }

    pub fn days(self) -> Option<u32> {
        match self {
            Self::Week => Some(RECENT_DAYS),
            Self::Month => Some(30),
            Self::All => None,
        }
    }

    pub fn time_limit(self) -> Duration {
        match self {
            Self::Week | Self::Month => Duration::from_secs(5),
            Self::All => Duration::from_secs(60),
        }
    }
}
