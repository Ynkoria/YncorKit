use serde::{Deserialize, Serialize};
use std::time::Duration;
use yncorkit_platform::overlay;

pub const FONTS: [&str; 12] = [
    "Segoe UI Variable Text",
    "Inter",
    "Segoe UI",
    "Aptos",
    "Bahnschrift",
    "Calibri",
    "Candara",
    "Corbel",
    "Tahoma",
    "Trebuchet MS",
    "Verdana",
    "Georgia",
];
const ACCENTS: [u32; 6] = [0xb76e79, 0xf5a32a, 0x834dcb, 0x2fae66, 0x1ba4b6, 0xa3213f];
const GLOWS: [u32; 6] = [0xe5b5aa, 0xf2b84b, 0xa678ea, 0x5fce8b, 0x4cc5d8, 0xd75a70];
pub const PERCENT_STEP: u32 = 5;
pub const MAX_CORNER: u32 = 40;
pub const NORMAL_CORNER: u32 = 12;
pub const NORMAL_GLOW: u32 = 45;
pub const NORMAL_GLASS: u32 = 85;

const MAX_CUSTOM: usize = 5;

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Base {
    #[default]
    Graphite,
    Onyx,
    Obsidian,
    Neon,
    Ice,
}

impl Base {
    pub const ALL: [Self; 5] = [Self::Graphite, Self::Onyx, Self::Obsidian, Self::Neon, Self::Ice];

    pub fn name(self) -> &'static str {
        match self {
            Self::Graphite => "graphite",
            Self::Onyx => "onyx",
            Self::Obsidian => "obsidian",
            Self::Neon => "neon",
            Self::Ice => "ice",
        }
    }

    pub fn colors(self) -> (u32, u32) {
        match self {
            Self::Graphite => (ACCENTS[0], GLOWS[0]),
            Self::Onyx => (0xc9992e, 0xe9c763),
            Self::Obsidian => (0x7d7d84, 0xa9a9b0),
            Self::Neon => (0xd81fc0, 0x2fd3ee),
            Self::Ice => (0x3f86a8, 0x74b4cf),
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TextSize {
    Small,
    #[default]
    Medium,
    Large,
}

impl TextSize {
    pub fn scale(self) -> f32 {
        match self {
            Self::Small => 0.92,
            Self::Medium => 1.,
            Self::Large => 1.1,
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Motion {
    Fast,
    #[default]
    Smooth,
    Off,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PageMotion {
    #[default]
    Slide,
    Side,
    Spring,
    Reveal,
    Fade,
}

impl PageMotion {
    pub const ALL: [Self; 5] = [Self::Slide, Self::Side, Self::Spring, Self::Reveal, Self::Fade];

    pub fn name(self) -> &'static str {
        match self {
            Self::Slide => "slide",
            Self::Side => "side",
            Self::Spring => "spring",
            Self::Reveal => "reveal",
            Self::Fade => "fade",
        }
    }
}

impl Motion {
    pub fn time(self, smooth: Duration) -> Duration {
        match self {
            _ if !overlay::animations_enabled() => Duration::ZERO,
            Self::Fast => smooth / 2,
            Self::Smooth => smooth,
            Self::Off => Duration::ZERO,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Theme {
    pub base: Base,
    pub accent: u32,
    pub glow: u32,
    pub custom: Vec<u32>,
    pub glass: u32,
    pub clearness: u32,
    pub corner: u32,
    pub glow_strength: u32,
    pub font: String,
    pub text_size: TextSize,
    pub motion: Motion,
    pub page_motion: PageMotion,
}

impl Default for Theme {
    fn default() -> Self {
        Self {
            base: Base::Graphite,
            accent: ACCENTS[0],
            glow: GLOWS[0],
            custom: Vec::new(),
            glass: NORMAL_GLASS,
            clearness: 70,
            corner: NORMAL_CORNER,
            glow_strength: NORMAL_GLOW,
            font: FONTS[0].to_owned(),
            text_size: TextSize::Medium,
            motion: Motion::Smooth,
            page_motion: PageMotion::Slide,
        }
    }
}

impl Theme {
    pub fn repaired(mut self) -> Self {
        for color in [&mut self.accent, &mut self.glow].into_iter().chain(&mut self.custom) {
            *color &= 0xffffff;
        }
        self.custom.truncate(MAX_CUSTOM);
        for part in [&mut self.glass, &mut self.clearness, &mut self.glow_strength] {
            *part = (*part).min(100);
        }
        self.corner = self.corner.min(MAX_CORNER);
        if !FONTS.contains(&self.font.as_str()) {
            self.font = FONTS[0].to_owned();
        }
        self
    }

    pub fn accents(&self) -> [u32; 6] {
        let mut colors = ACCENTS;
        colors[0] = self.base.colors().0;
        colors
    }

    pub fn glows(&self) -> [u32; 6] {
        let mut colors = GLOWS;
        colors[0] = self.base.colors().1;
        colors
    }

    pub fn choose_base(&mut self, base: Base) {
        self.base = base;
        (self.accent, self.glow) = base.colors();
    }

    pub fn add_custom(&mut self, color: u32) {
        self.custom.retain(|known| *known != color);
        self.custom.push(color);
        if self.custom.len() > MAX_CUSTOM {
            self.custom.remove(0);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn broken_values_are_repaired() {
        let broken = Theme {
            accent: 0xff_123456,
            custom: vec![1; 20],
            glass: 900,
            corner: 900,
            font: "Wingdings".to_owned(),
            ..Theme::default()
        };
        let repaired = broken.repaired();
        assert_eq!((repaired.accent, repaired.custom.len()), (0x123456, MAX_CUSTOM));
        assert_eq!((repaired.glass, repaired.corner), (100, MAX_CORNER));
        assert_eq!(repaired.font, FONTS[0]);
        assert_eq!(Theme::default().repaired(), Theme::default());
    }

    #[test]
    fn the_newest_custom_colors_stay() {
        let mut theme = Theme::default();
        (1..=7).chain([4]).for_each(|color| theme.add_custom(color));
        assert_eq!(theme.custom, [3, 5, 6, 7, 4]);
    }
}
