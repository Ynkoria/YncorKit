use serde::Deserialize;
use std::fmt::{Display, Formatter, self};
use yncorkit_cleanup::Place;

const MAX_ID_LENGTH: usize = 40;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Deserialize)]
#[serde(try_from = "String")]
pub struct Version([u16; 3]);

#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Manifest {
    pub id: String,
    pub version: Version,
    pub needs_app: Version,
    pub places: Vec<Place>,
}

impl Version {
    pub fn of_app() -> Option<Self> {
        Self::parse(env!("CARGO_PKG_VERSION"))
    }

    fn parse(text: &str) -> Option<Self> {
        let parts: Option<Vec<u16>> = text.split('.').map(|part| part.parse().ok()).collect();
        Some(Self(parts?.try_into().ok()?))
    }
}

impl TryFrom<String> for Version {
    type Error = &'static str;

    fn try_from(text: String) -> Result<Self, Self::Error> {
        Self::parse(&text).ok_or("a version has three numbers")
    }
}

impl Display for Version {
    fn fmt(&self, formatter: &mut Formatter) -> fmt::Result {
        let [major, minor, patch] = self.0;
        write!(formatter, "{major}.{minor}.{patch}")
    }
}

pub fn is_valid_id(id: &str) -> bool {
    (1..=MAX_ID_LENGTH).contains(&id.len())
        && id.bytes().all(|letter| letter.is_ascii_lowercase() || letter == b'_')
}
