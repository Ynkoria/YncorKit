use serde::{Deserialize, Serialize};
use super::{Mode, Tool};
use yncorkit_calculator::Angle;
use yncorkit_colors::Color;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ColorFormat {
    #[default]
    Hex,
    Rgb,
    Hsl,
}

impl ColorFormat {
    pub fn write(self, color: Color) -> String {
        match self {
            Self::Hex => color.hex(),
            Self::Rgb => color.rgb_text(),
            Self::Hsl => color.hsl_text(),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ToolOptions {
    pub in_app: Vec<Tool>,
    pub rescan: bool,
    pub note_stays: bool,
    pub calculator_full: bool,
    pub calculator_copies: bool,
    pub calculator_radians: bool,
    pub calculator_start: Mode,
    pub currency_from: String,
    pub currency_to: String,
    pub color_format: ColorFormat,
    pub color_strip: bool,
    pub color_panel: bool,
    pub screenshot_saves: bool,
    pub screenshot_copies: bool,
    pub ruler_straight: bool,
    pub sound_step: u32,
    pub system_seconds: u64,
}

impl Default for ToolOptions {
    fn default() -> Self {
        Self {
            in_app: Vec::new(),
            rescan: true,
            note_stays: false,
            calculator_full: false,
            calculator_copies: true,
            calculator_radians: false,
            calculator_start: Mode::Normal,
            currency_from: "USD".to_owned(),
            currency_to: "TRY".to_owned(),
            color_format: ColorFormat::Hex,
            color_strip: true,
            color_panel: false,
            screenshot_saves: true,
            screenshot_copies: true,
            ruler_straight: false,
            sound_step: 5,
            system_seconds: 1,
        }
    }
}

impl ToolOptions {
    pub fn angle(&self) -> Angle {
        if self.calculator_radians { Angle::Radians } else { Angle::Degrees }
    }
}
