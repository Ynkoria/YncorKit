use super::choice::choices;
use crate::taskbar::visuals::Kind;
use serde::{Deserialize, Serialize};
use yncorkit_audio::{Emphasis, Manner};

pub const WIDTH: [u32; 2] = [80, 480];
pub const DELAY: [u32; 2] = [0, 400];
pub const BRIGHTNESS: [u32; 2] = [40, 160];
pub const VIVIDNESS: [u32; 2] = [0, 200];
pub const SPEED: [u32; 2] = [30, 200];
pub const RATES: [u32; 3] = [15, 30, 60];

const FASTEST_DRIFT: f32 = 0.12;

choices!(Place { Part = "part", Behind = "behind" });

choices!(Mood { Balanced = "balanced", Calm = "calm", Lively = "lively", Own = "own" });

choices!(Tint {
    Cover = "cover",
    Theme = "theme",
    Above = "above",
    Rose = "rose",
    Sea = "sea",
    Forest = "forest",
    Sunset = "sunset",
    Aurora = "aurora",
    Ember = "ember",
    Gold = "gold",
    Candy = "candy",
    Violet = "violet",
    Neon = "neon",
    Dusk = "dusk",
    Ice = "ice",
    Mint = "mint",
    White = "white",
    Own = "own",
});

choices!(AtRest { Hide = "hide", Stay = "stay" });

choices!(Saving { Calm = "calm", Off = "off", Same = "same" });

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct MusicStyle {
    pub kind: Kind,
    pub variant: u32,
    pub place: Place,
    pub mood: Mood,
    pub sensitivity: u32,
    pub smoothness: u32,
    pub tint: Tint,
    pub own: [u32; 3],
    #[serde(rename = "reversed")]
    pub is_reversed: bool,
    pub brightness: u32,
    pub vividness: u32,
    pub drift: u32,
    pub speed: u32,
    pub width: u32,
    pub opacity: u32,
    pub emphasis: Emphasis,
    pub rate: u32,
    pub delay: u32,
    pub changes: bool,
    pub at_rest: AtRest,
    pub on_battery: Saving,
}

impl Default for MusicStyle {
    fn default() -> Self {
        Self {
            kind: Kind::default(),
            variant: Kind::default().start(),
            place: Place::Part,
            mood: Mood::Own,
            sensitivity: 100,
            smoothness: 0,
            tint: Tint::Own,
            own: [0xffd27a, 0xee8e7d, 0xe0567f],
            is_reversed: false,
            brightness: 100,
            vividness: 100,
            drift: 0,
            speed: 100,
            width: 220,
            opacity: 100,
            emphasis: Emphasis::Even,
            rate: 60,
            delay: 0,
            changes: false,
            at_rest: AtRest::Hide,
            on_battery: Saving::Calm,
        }
    }
}

impl MusicStyle {
    pub fn repaired(mut self) -> Self {
        self.sensitivity = self.sensitivity.clamp(10, 100);
        self.smoothness = self.smoothness.min(100);
        self.width = self.width.clamp(WIDTH[0], WIDTH[1]);
        self.opacity = self.opacity.clamp(20, 100);
        self.delay = self.delay.min(DELAY[1]);
        self.variant %= 3;
        self.brightness = self.brightness.clamp(BRIGHTNESS[0], BRIGHTNESS[1]);
        self.vividness = self.vividness.min(VIVIDNESS[1]);
        self.drift = self.drift.min(100);
        self.speed = self.speed.clamp(SPEED[0], SPEED[1]);
        self.own = self.own.map(|color| color & 0xffffff);
        if !RATES.contains(&self.rate) {
            self.rate = 60;
        }
        self
    }

    pub fn choose_kind(&mut self, kind: Kind) {
        if self.kind != kind {
            (self.kind, self.variant) = (kind, kind.start());
        }
    }

    pub fn variant_of(&self, kind: Kind) -> u32 {
        if self.kind == kind { self.variant } else { kind.start() }
    }

    pub fn pace(&self) -> f32 {
        self.speed as f32 / 100.
    }

    pub fn color_pace(&self) -> f32 {
        self.drift as f32 / 100. * FASTEST_DRIFT
    }

    pub fn choose_mood(&mut self, mood: Mood) {
        self.mood = mood;
        let wanted = match mood {
            Mood::Calm => (40, 85),
            Mood::Balanced => (50, 45),
            Mood::Lively => (70, 12),
            Mood::Own => return,
        };
        (self.sensitivity, self.smoothness) = wanted;
    }

    pub fn manner(&self, kind: Kind, saves_power: bool) -> Manner {
        let is_calm = self.mood == Mood::Calm || saves_power && self.on_battery == Saving::Calm;
        Manner {
            sensitivity: self.sensitivity,
            smoothness: self.smoothness,
            delay: self.delay,
            emphasis: self.emphasis,
            is_calm,
            reads_notes: kind.reads_notes(),
        }
    }

    pub fn used_rate(&self, saves_power: bool) -> u32 {
        if saves_power && self.on_battery == Saving::Calm { 15 } else { self.rate }
    }
}
