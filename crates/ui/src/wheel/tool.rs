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
    Mods,
    Converter,
    Clipboard,
    Stopwatch,
    Media,
    Brightness,
    VideoRecorder,
}

pub const APP_TOOLS: [Tool; 9] = [
    Tool::Tools,
    Tool::Settings,
    Tool::Scan,
    Tool::Speed,
    Tool::Cleanup,
    Tool::Warnings,
    Tool::History,
    Tool::Internet,
    Tool::Mods,
];

pub const WHEEL_TOOLS: [Tool; 13] = [
    Tool::QuickNote,
    Tool::Calculator,
    Tool::ColorPicker,
    Tool::Screenshot,
    Tool::VideoRecorder,
    Tool::Ruler,
    Tool::Clipboard,
    Tool::Stopwatch,
    Tool::Converter,
    Tool::Sound,
    Tool::Media,
    Tool::Brightness,
    Tool::System,
];

impl Tool {
    pub fn covers_screen(self) -> bool {
        matches!(self, Self::ColorPicker | Self::Screenshot | Self::Ruler)
    }

    pub fn page(self) -> Option<Page> {
        Some(match self {
            Self::Scan => Page::Scan,
            Self::Warnings => Page::Home,
            Self::Speed => Page::Speed,
            Self::Cleanup => Page::Cleanup,
            Self::History => Page::History,
            Self::Internet | Self::Tools => Page::Tools,
            Self::Settings => Page::Settings,
            Self::Mods => Page::Developer,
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
            Self::Mods => "mods",
            Self::Converter => "converter",
            Self::Clipboard => "clipboard",
            Self::Stopwatch => "stopwatch",
            Self::Media => "media",
            Self::Brightness => "brightness",
            Self::VideoRecorder => "video_recorder",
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
            Self::Mods => icon!("plugin"),
            Self::Converter => icon!("swap"),
            Self::Clipboard => icon!("clipboard"),
            Self::Stopwatch => icon!("stopwatch"),
            Self::Media => icon!("media"),
            Self::Brightness => icon!("sun"),
            Self::VideoRecorder => icon!("video"),
        }
    }

    pub fn wheel_icon(self) -> Svg {
        if self == Self::Settings { icon!("levels") } else { self.icon() }
    }
}
