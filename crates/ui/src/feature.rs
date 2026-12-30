use crate::style::icon;
use gpui::Svg;
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Feature {
    Recorder,
    Editor,
}

impl Feature {
    pub const ALL: [Self; 2] = [Self::Recorder, Self::Editor];

    pub fn name(self) -> &'static str {
        match self {
            Self::Recorder => "recorder",
            Self::Editor => "editor",
        }
    }

    pub fn icon(self) -> Svg {
        match self {
            Self::Recorder => icon!("video"),
            Self::Editor => icon!("film"),
        }
    }
}
