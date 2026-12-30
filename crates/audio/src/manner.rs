use serde::{Deserialize, Serialize};

const NORMAL: f32 = 50.;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Emphasis {
    #[default]
    Even,
    Bass,
    Treble,
}

impl Emphasis {
    pub const ALL: [Self; 3] = [Self::Even, Self::Bass, Self::Treble];

    pub fn name(self) -> &'static str {
        match self {
            Self::Even => "even",
            Self::Bass => "bass",
            Self::Treble => "treble",
        }
    }

    pub(crate) fn weight(self, part: f32) -> f32 {
        match self {
            Self::Even => 1.,
            Self::Bass => 1. + 0.9 * (1. - part * 2.),
            Self::Treble => 1. + 0.9 * (part * 2. - 1.),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Manner {
    pub sensitivity: u32,
    pub smoothness: u32,
    pub delay: u32,
    pub emphasis: Emphasis,
    pub is_calm: bool,
    pub reads_notes: bool,
}

impl Manner {
    pub(crate) fn strength(&self) -> f32 {
        let calm = if self.is_calm { 0.62 } else { 1. };
        self.sensitivity as f32 / NORMAL * calm
    }

    pub(crate) fn rise(&self) -> f32 {
        if self.is_calm { 0.16 } else { self.between(0.012, 0.09) }
    }

    pub(crate) fn fall(&self) -> f32 {
        if self.is_calm { 0.85 } else { self.between(0.09, 0.6) }
    }

    pub(crate) fn needle(&self) -> f32 {
        if self.is_calm { 0.5 } else { 0.11 }
    }

    pub(crate) fn beat_fall(&self) -> f32 {
        if self.is_calm { 0.7 } else { 0.22 }
    }

    pub(crate) fn beat_pause(&self) -> f32 {
        if self.is_calm { 0.55 } else { 0.24 }
    }

    pub(crate) fn beat_strength(&self) -> f32 {
        if self.is_calm { 0.4 } else { 1. }
    }

    fn between(&self, first: f32, last: f32) -> f32 {
        first + (last - first) * (self.smoothness.min(100) as f32 / 100.)
    }
}

pub(crate) fn ease(old: f32, new: f32, passed: f32, time: f32) -> f32 {
    old + (new - old) * (1. - (-passed / time).exp())
}
