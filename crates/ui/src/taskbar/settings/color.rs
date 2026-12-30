use super::choice::choices;
use serde::{Deserialize, Serialize};

choices!(Fill {
    Windows = "windows",
    Ambience = "ambience" or "live",
    Soft = "soft",
    Theme = "theme",
    Solid = "solid",
    Gradient = "gradient",
    Glass = "glass",
    Clear = "clear",
});

choices!(Guard { Balanced = "balanced", Off = "off", High = "high" });

choices!(Ink { Auto = "auto", Light = "light", Dark = "dark", Own = "own" });

choices!(Special { Same = "same", Clear = "clear", Solid = "solid", Glass = "glass" });

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ColorStyle {
    pub fill: Fill,
    pub first: u32,
    pub second: u32,
    pub angle: u32,
    pub opacity: u32,
    pub dim: u32,
    pub glow: u32,
    pub guard: Guard,
    pub ink: Ink,
    pub own_ink: u32,
    pub has_light: bool,
    pub light: Option<u32>,
    pub has_border: bool,
    pub on_desktop: Special,
    pub on_filled: Special,
}

const MATTE: u32 = 0x18181b;

impl ColorStyle {
    pub fn is_matte(&self) -> bool {
        self.fill == Fill::Solid && self.first == MATTE
    }

    pub fn make_matte(&mut self) {
        if !self.is_matte() {
            (self.fill, self.first, self.opacity) = (Fill::Solid, MATTE, 100);
        }
    }

    pub fn make_own(&mut self) {
        if self.is_matte() {
            self.first = Self::default().first;
        }
        if !matches!(self.fill, Fill::Gradient | Fill::Glass) {
            self.fill = Fill::Solid;
        }
    }
}

impl Default for ColorStyle {
    fn default() -> Self {
        Self {
            fill: Fill::Windows,
            first: 0x2a1f24,
            second: 0xb76e79,
            angle: 90,
            opacity: 90,
            dim: 0,
            glow: 65,
            guard: Guard::Balanced,
            ink: Ink::Auto,
            own_ink: 0xffffff,
            has_light: false,
            light: None,
            has_border: false,
            on_desktop: Special::Same,
            on_filled: Special::Same,
        }
    }
}

impl ColorStyle {
    pub fn repaired(mut self) -> Self {
        for color in [&mut self.first, &mut self.second, &mut self.own_ink] {
            *color &= 0xffffff;
        }
        self.light = self.light.map(|color| color & 0xffffff);
        self.angle %= 360;
        self.opacity = self.opacity.min(100);
        self.dim = self.dim.min(90);
        self.glow = self.glow.clamp(10, 100);
        self
    }
}
