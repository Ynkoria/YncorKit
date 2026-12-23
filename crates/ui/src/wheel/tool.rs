use crate::main_window::Page;
use crate::style::icon;
use gpui::Svg;
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Tool {
    Scan,
    Speed,
    Cleanup,
    Warnings,
    History,
    Internet,
    Tools,
    Settings,
    QuickNote,
    #[serde(alias = "screen_sum")]
    Calculator,
    ColorPicker,
    Screenshot,
    Ruler,
    Sound,
    System,
}

pub const ALL_TOOLS: [Tool; 15] = [
    Tool::Tools,
    Tool::Settings,
    Tool::QuickNote,
    Tool::Calculator,
    Tool::ColorPicker,
    Tool::Screenshot,
    Tool::Ruler,
    Tool::Sound,
    Tool::System,
    Tool::Scan,
    Tool::Speed,
    Tool::Cleanup,
    Tool::Warnings,
    Tool::History,
    Tool::Internet,
];

impl Tool {
    pub fn covers_screen(self) -> bool {
        matches!(self, Self::ColorPicker | Self::Screenshot | Self::Ruler)
    }

    pub fn page(self) -> Option<Page> {
        Some(match self {
            Self::Scan => Page::Home,
            Self::Speed => Page::Speed,
            Self::Cleanup => Page::Cleanup,
            Self::Warnings => Page::Warnings,
            Self::History => Page::History,
            Self::Internet | Self::Tools => Page::Tools,
            Self::Settings => Page::Settings,
            _ => return None,
        })
    }

    pub fn takes_text(self) -> bool {
        matches!(self, Self::QuickNote | Self::Calculator)
    }

    pub fn name(self) -> &'static str {
        match self {
            Self::Scan => "scan",
            Self::Speed => "speed",
            Self::Cleanup => "cleanup",
            Self::Warnings => "warnings",
            Self::History => "history",
            Self::Internet => "internet",
            Self::Tools => "tools",
            Self::Settings => "settings",
            Self::QuickNote => "quick_note",
            Self::Calculator => "calculator",
            Self::ColorPicker => "color_picker",
            Self::Screenshot => "screenshot",
            Self::Ruler => "ruler",
            Self::Sound => "sound",
            Self::System => "system",
        }
    }

    pub fn icon(self) -> Svg {
        match self {
            Self::Scan => icon!("scan"),
            Self::Speed => icon!("speed"),
            Self::Cleanup => icon!("clean"),
            Self::Warnings => icon!("warning"),
            Self::History => icon!("clock"),
            Self::Internet => icon!("globe"),
            Self::Tools => icon!("toolbox"),
            Self::Settings => icon!("sliders"),
            Self::QuickNote => icon!("note"),
            Self::Calculator => icon!("calculator"),
            Self::ColorPicker => icon!("picker"),
            Self::Screenshot => icon!("camera"),
            Self::Ruler => icon!("ruler"),
            Self::Sound => icon!("sound"),
            Self::System => icon!("gauge"),
        }
    }

    pub fn wheel_icon(self) -> Svg {
        if self == Self::Settings { icon!("levels") } else { self.icon() }
    }
}
