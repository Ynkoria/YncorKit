use super::choice::choices;
use super::decor::{Layer, Near, OFFSET, Shade, Share, sound};
use super::{AtRest, Mood, MusicStyle, Tint};
use crate::taskbar::visuals::corners::{Model, Nook};
use serde::{Deserialize, Serialize};

pub const SIZE: [u32; 2] = [140, 440];

choices!(Low { Above = "above", Exact = "exact" });

choices!(Bunch {
    Mixed = "mixed",
    Garden = "garden",
    Party = "party",
    Undersea = "undersea",
    Space = "space",
    Paper = "paper",
});

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Corner {
    pub is_on: bool,
    pub model: Model,
    pub variant: u32,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct CornerStyle {
    pub enabled: bool,
    pub corners: [Corner; 4],
    pub size: u32,
    pub across: u32,
    pub down: u32,
    pub share: Share,
    pub low: Low,
    pub near: Near,
    pub layer: Layer,
    pub shade: Shade,
    pub is_private: bool,
    pub music: MusicStyle,
}

impl Default for CornerStyle {
    fn default() -> Self {
        Self {
            enabled: false,
            corners: Bunch::Mixed.corners(),
            size: 280,
            across: 0,
            down: 0,
            share: Share::Together,
            low: Low::Above,
            near: Near::Fade,
            layer: Layer::Above,
            shade: Shade::Light,
            is_private: false,
            music: sound(Tint::Cover, AtRest::Stay, Mood::Balanced, 100),
        }
    }
}

impl Bunch {
    pub fn corners(self) -> [Corner; 4] {
        let models = match self {
            Self::Mixed => [(Model::Lanterns, 0), (Model::Ivy, 0), (Model::Curious, 0), (Model::Crystal, 0)],
            Self::Garden => [(Model::Ivy, 0), (Model::Ivy, 0), (Model::Curious, 1), (Model::Ivy, 0)],
            Self::Party => [(Model::Lanterns, 0), (Model::Lanterns, 0), (Model::Fan, 0), (Model::Fan, 0)],
            Self::Undersea => [(Model::Honey, 0), (Model::Honey, 0), (Model::Octopus, 1), (Model::Octopus, 1)],
            Self::Space => [(Model::Orbit, 0), (Model::Web, 0), (Model::Circuit, 0), (Model::Crystal, 0)],
            Self::Paper => [(Model::Page, 0), (Model::Page, 0), (Model::Fan, 0), (Model::Tiles, 0)],
        };
        models.map(|(model, variant)| Corner { is_on: true, model, variant })
    }
}

impl CornerStyle {
    pub fn repaired(mut self) -> Self {
        self.size = self.size.clamp(SIZE[0], SIZE[1]);
        self.across = self.across.min(OFFSET[1]);
        self.down = self.down.min(OFFSET[1]);
        self.corners.iter_mut().for_each(|corner| corner.variant %= 3);
        self.music = self.music.repaired();
        self
    }

    pub fn of(&self, nook: Nook) -> &Corner {
        &self.corners[nook as usize]
    }

    pub fn open(&self) -> impl Iterator<Item = Nook> {
        Nook::ALL.iter().copied().filter(|nook| self.of(*nook).is_on)
    }

    pub fn bunch(&self) -> Option<Bunch> {
        Bunch::ALL.iter().copied().find(|bunch| bunch.corners() == self.corners)
    }

    pub fn choose_model(&mut self, nook: Nook, model: Model) {
        let corner = &mut self.corners[nook as usize];
        if corner.model != model {
            (corner.model, corner.variant) = (model, 0);
        }
        corner.is_on = true;
    }

    pub fn copy_to_all(&mut self, nook: Nook) {
        let Corner { model, variant, .. } = *self.of(nook);
        for corner in &mut self.corners {
            (corner.model, corner.variant) = (model, variant);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn corners_start_closed_and_as_they_were_picked() {
        let style = CornerStyle::default();
        assert!(!style.enabled);
        assert_eq!(style.clone().repaired(), style);
        assert_eq!((style.bunch(), style.open().count()), (Some(Bunch::Mixed), 4));
    }

    #[test]
    fn one_corner_can_give_its_model_to_the_others() {
        let mut style = CornerStyle::default();
        style.choose_model(Nook::TopRight, Model::Web);
        style.corners[1].variant = 2;
        style.copy_to_all(Nook::TopRight);
        assert!(style.corners.iter().all(|corner| (corner.model, corner.variant) == (Model::Web, 2)));
    }
}
