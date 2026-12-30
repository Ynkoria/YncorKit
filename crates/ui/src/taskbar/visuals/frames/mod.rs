mod aquarium;
mod bulbs;
mod clockwork;
mod comet;
mod dragon;
mod drip;
mod frost;
mod jewel;
mod railway;
mod rim;
mod sparks;
mod tube;
mod vine;
mod warp;

pub use rim::Rim;

use super::{Pen, Tones};
use yncorkit_audio::Sound;

#[derive(Clone, Copy, Debug)]
pub struct Lap<'a> {
    pub rim: &'a Rim,
    pub passed: f32,
    pub variant: u32,
    pub is_calm: bool,
}

impl Lap<'_> {
    fn choose(&self, lively: f32, calm: f32) -> f32 {
        if self.is_calm { calm } else { lively }
    }

    fn key(&self) -> [u32; 4] {
        [self.rim.width, self.rim.height, self.rim.thick, self.variant as f32].map(f32::to_bits)
    }
}

pub trait Frame {
    fn step(&mut self, sound: &Sound, lap: &Lap);
    fn paint(&self, sound: &Sound, lap: &Lap, tones: &Tones, pen: &mut Pen);
}

macro_rules! figures {
    ($first:ident = $first_name:literal in $first_file:path $(, $figure:ident = $name:literal in $file:path)* $(,)?) => {
        crate::taskbar::settings::choice::choices!(Figure { $first = $first_name $(, $figure = $name)* });

        impl Figure {
            pub fn create(self) -> Box<dyn Frame> {
                match self {
                    Self::$first => Box::<$first_file>::default(),
                    $(Self::$figure => Box::<$file>::default(),)*
                }
            }
        }
    };
}

figures! {
    Tube = "tube" in tube::Tube,
    Vine = "vine" in vine::Vine,
    Clockwork = "clockwork" in clockwork::Clockwork,
    Dragon = "dragon" in dragon::Dragon,
    Drip = "drip" in drip::Drip,
    Frost = "frost" in frost::Frost,
    Aquarium = "aquarium" in aquarium::Aquarium,
    Sparks = "sparks" in sparks::Sparks,
    Bulbs = "bulbs" in bulbs::Bulbs,
    Railway = "railway" in railway::Railway,
    Comet = "comet" in comet::Comet,
    Warp = "warp" in warp::Warp,
    Jewel = "jewel" in jewel::Jewel,
}

impl Figure {
    pub fn start(self) -> u32 {
        if self == Self::Tube { 2 } else { 0 }
    }

    pub fn reads_song(self) -> bool {
        self == Self::Vine
    }
}

fn follow(old: &mut f32, wanted: f32, passed: f32, [rising, falling]: [f32; 2]) {
    let time = if wanted > *old { rising } else { falling };
    *old = super::kit::near(*old, wanted, passed, time);
}

fn newest<T>(list: &mut Vec<T>, most: usize) {
    let extra = list.len().saturating_sub(most);
    list.drain(..extra);
}

#[cfg(test)]
mod tests {
    use super::*;
    use yncorkit_audio::{Emphasis, Example, Manner};

    #[test]
    fn every_figure_keeps_working_in_every_size() {
        let manner = Manner {
            sensitivity: 100,
            smoothness: 0,
            delay: 0,
            emphasis: Emphasis::Even,
            is_calm: false,
            reads_notes: false,
        };
        let rims = [Rim::new(1920., 1080., 36.), Rim::new(320., 240., 72.), Rim::new(900., 500., 16.)];
        for figure in Figure::ALL {
            let (mut frame, mut example) = (figure.create(), Example::default());
            for (variant, rim) in (0..3).flat_map(|variant| rims.iter().map(move |rim| (variant, rim))) {
                for passed in [1. / 30., 0.12] {
                    for _ in 0..60 {
                        example.step(passed, &manner);
                        frame.step(example.sound(), &Lap { rim, passed, variant, is_calm: variant == 1 });
                    }
                }
            }
        }
    }
}
