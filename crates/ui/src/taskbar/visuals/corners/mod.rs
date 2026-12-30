mod circuit;
mod crystal;
mod curious;
mod fan;
mod honey;
mod ivy;
mod lanterns;
mod octopus;
mod orbit;
mod page;
mod tiles;
mod tools;
mod web;

use super::{Pen, Tones};
use yncorkit_audio::Sound;

pub const SIDE: f32 = 240.;

crate::taskbar::settings::choice::choices!(Nook {
    TopLeft = "top_left",
    TopRight = "top_right",
    BottomLeft = "bottom_left",
    BottomRight = "bottom_right",
});

impl Nook {
    pub fn is_top(self) -> bool {
        matches!(self, Self::TopLeft | Self::TopRight)
    }

    pub fn is_left(self) -> bool {
        matches!(self, Self::TopLeft | Self::BottomLeft)
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Spot {
    pub nook: Nook,
    pub passed: f32,
    pub variant: u32,
    pub is_calm: bool,
}

impl Spot {
    fn choose(&self, lively: f32, calm: f32) -> f32 {
        if self.is_calm { calm } else { lively }
    }

    fn down(&self) -> f32 {
        if self.nook.is_top() { 1. } else { -1. }
    }

    fn place(&self) -> f32 {
        self.nook as u32 as f32
    }

    fn seed(&self, first: u32, each: u32) -> u32 {
        first + self.nook as u32 * each
    }
}

pub trait Figure {
    fn step(&mut self, sound: &Sound, spot: &Spot);
    fn paint(&self, sound: &Sound, spot: &Spot, tones: &Tones, pen: &mut Pen);
}

macro_rules! models {
    ($first:ident = $first_name:literal in $first_file:path $(, $model:ident = $name:literal in $file:path)* $(,)?) => {
        crate::taskbar::settings::choice::choices!(Model { $first = $first_name $(, $model = $name)* });

        impl Model {
            pub fn create(self) -> Box<dyn Figure> {
                match self {
                    Self::$first => Box::<$first_file>::default(),
                    $(Self::$model => Box::<$file>::default(),)*
                }
            }
        }
    };
}

models! {
    Ivy = "ivy" in ivy::Ivy,
    Web = "web" in web::Web,
    Page = "page" in page::Page,
    Orbit = "orbit" in orbit::Orbit,
    Fan = "fan" in fan::Fan,
    Octopus = "octopus" in octopus::Octopus,
    Honey = "honey" in honey::Honey,
    Crystal = "crystal" in crystal::Crystal,
    Tiles = "tiles" in tiles::Tiles,
    Lanterns = "lanterns" in lanterns::Lanterns,
    Curious = "curious" in curious::Curious,
    Circuit = "circuit" in circuit::Circuit,
}

#[cfg(test)]
mod tests {
    use super::*;
    use yncorkit_audio::{Emphasis, Example, Manner};

    #[test]
    fn every_model_keeps_working_in_every_corner() {
        let manner = Manner {
            sensitivity: 100,
            smoothness: 0,
            delay: 0,
            emphasis: Emphasis::Even,
            is_calm: false,
            reads_notes: false,
        };
        for (model, nook) in Model::ALL.iter().flat_map(|model| Nook::ALL.iter().map(move |nook| (model, *nook))) {
            let (mut figure, mut example) = (model.create(), Example::default());
            for variant in [0, 1, 2, 0] {
                for passed in [1. / 60., 1. / 15., 0.12] {
                    for _ in 0..90 {
                        example.step(passed, &manner);
                        figure.step(example.sound(), &Spot { nook, passed, variant, is_calm: variant == 1 });
                    }
                }
            }
        }
    }
}
