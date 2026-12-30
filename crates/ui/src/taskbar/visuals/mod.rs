mod bars;
mod city;
pub mod corners;
mod edge_light;
pub mod frames;
mod heartbeat;
mod ink;
mod kit;
mod light;
mod meadow;
mod mountains;
mod nature;
mod needles;
mod paint;
mod pen;
mod piano;
mod place;
mod random;
mod reach;
mod shape;
mod silk;
mod town;
mod trail;
mod tunes;
mod water;
mod wheel;

pub use ink::{BLACK, Ink, Tones, WHITE};
pub use paint::Paint;
pub use pen::Pen;

use yncorkit_audio::Sound;

pub const COVER_SIDE: usize = 8;
pub const DESIGN_HEIGHT: f32 = 48.;

#[derive(Clone, Copy, Debug)]
pub struct Stage<'a> {
    pub width: f32,
    pub height: f32,
    pub passed: f32,
    pub variant: u32,
    pub is_calm: bool,
    pub words: &'a str,
    pub cover: Option<&'a Cover>,
}

pub type Cover = [u32; COVER_SIDE * COVER_SIDE];

pub trait Visual {
    fn step(&mut self, sound: &Sound, stage: &Stage);
    fn paint(&self, sound: &Sound, stage: &Stage, tones: &Tones, pen: &mut Pen);
}

crate::taskbar::settings::choice::choices!(Group {
    Classic = "classic",
    Nature = "nature",
    Town = "town",
    Light = "light",
    Tunes = "tunes",
});

macro_rules! visuals {
    (
        $first:ident = $first_name:literal in $first_group:ident $first_file:path
        $(, $kind:ident = $name:literal in $group:ident $file:path)* $(,)?
    ) => {
        crate::taskbar::settings::choice::choices!(Kind {
            $first = $first_name $(, $kind = $name)*
        });

        impl Kind {
            pub fn create(self) -> Box<dyn Visual> {
                match self {
                    Self::$first => Box::<$first_file>::default(),
                    $(Self::$kind => Box::<$file>::default(),)*
                }
            }

            pub fn group(self) -> Group {
                match self {
                    Self::$first => Group::$first_group,
                    $(Self::$kind => Group::$group,)*
                }
            }
        }
    };
}

visuals! {
    Silk = "silk" in Classic silk::Silk,
    Bars = "bars" in Classic bars::Bars,
    Water = "water" in Classic water::Water,
    City = "city" in Classic city::City,
    Wheel = "wheel" in Classic wheel::Wheel,
    EdgeLight = "edge_light" in Classic edge_light::EdgeLight,
    Mountains = "mountains" in Classic mountains::Mountains,
    Heartbeat = "heartbeat" in Classic heartbeat::Heartbeat,
    Piano = "piano" in Classic piano::Piano,
    Meadow = "meadow" in Classic meadow::Meadow,
    Needles = "needles" in Classic needles::Needles,
    Trail = "trail" in Classic trail::Trail,
    Aurora = "aurora" in Nature nature::aurora::Aurora,
    RainWindow = "rain_window" in Nature nature::rain_window::RainWindow,
    Fire = "fire" in Nature nature::fire::Fire,
    Ocean = "ocean" in Nature nature::ocean::Ocean,
    StarSigns = "star_signs" in Nature nature::star_signs::StarSigns,
    Storm = "storm" in Nature nature::storm::Storm,
    Snow = "snow" in Nature nature::snow::Snow,
    Volcano = "volcano" in Nature nature::volcano::Volcano,
    Blossom = "blossom" in Nature nature::blossom::Blossom,
    Birds = "birds" in Nature nature::birds::Birds,
    Jellyfish = "jellyfish" in Nature nature::jellyfish::Jellyfish,
    Moons = "moons" in Nature nature::moons::Moons,
    Koi = "koi" in Nature nature::koi::Koi,
    Neon = "neon" in Town town::neon::Neon,
    Train = "train" in Town town::train::Train,
    Bridge = "bridge" in Town town::bridge::Bridge,
    Elevators = "elevators" in Town town::elevators::Elevators,
    Departures = "departures" in Town town::departures::Departures,
    Gears = "gears" in Town town::gears::Gears,
    Engine = "engine" in Town town::engine::Engine,
    Factory = "factory" in Town town::factory::Factory,
    Runner = "runner" in Town town::runner::Runner,
    Cave = "cave" in Town town::cave::Cave,
    Race = "race" in Town town::race::Race,
    Jelly = "jelly" in Town town::jelly::Jelly,
    Pinball = "pinball" in Town town::pinball::Pinball,
    Diamond = "diamond" in Light light::diamond::Diamond,
    LiquidMetal = "liquid_metal" in Light light::metal::LiquidMetal,
    Sand = "sand" in Light light::sand::Sand,
    Helix = "helix" in Light light::helix::Helix,
    Origami = "origami" in Light light::origami::Origami,
    Kaleidoscope = "kaleidoscope" in Light light::kaleidoscope::Kaleidoscope,
    Spotlights = "spotlights" in Light light::spotlights::Spotlights,
    Rug = "rug" in Light light::rug::Rug,
    Moire = "moire" in Light light::moire::Moire,
    Cubes = "cubes" in Light light::cubes::Cubes,
    LightPen = "light_pen" in Light light::light_pen::LightPen,
    Strings = "strings" in Tunes tunes::strings::Strings,
    Record = "record" in Tunes tunes::record::Record,
    Cassette = "cassette" in Tunes tunes::cassette::Cassette,
    Accordion = "accordion" in Tunes tunes::accordion::Accordion,
    Staff = "staff" in Tunes tunes::staff::Staff,
    Xylophone = "xylophone" in Tunes tunes::xylophone::Xylophone,
    Speakers = "speakers" in Tunes tunes::speakers::Speakers,
    Wordmark = "wordmark" in Tunes tunes::wordmark::Wordmark,
    Emblem = "emblem" in Tunes tunes::emblem::Emblem,
    Mosaic = "mosaic" in Tunes tunes::mosaic::Mosaic,
}

impl Kind {
    pub fn start(self) -> u32 {
        match self {
            Self::Silk | Self::Wheel | Self::Meadow | Self::Diamond | Self::Origami => 2,
            Self::LightPen | Self::Ocean | Self::Volcano => 1,
            _ => 0,
        }
    }

    pub fn reads_song(self) -> bool {
        matches!(self, Self::Trail | Self::Departures | Self::Record | Self::Cassette | Self::Mosaic)
    }

    pub fn reads_notes(self) -> bool {
        matches!(self, Self::Piano | Self::Accordion | Self::Staff | Self::Xylophone)
    }

    pub fn zoom(self, height: f32) -> f32 {
        if self.group() == Group::Classic { 1. } else { (height / DESIGN_HEIGHT).max(0.1) }
    }

    pub fn after(self) -> Self {
        let place = Self::ALL.iter().position(|kind| *kind == self).unwrap_or_default();
        Self::ALL[(place + 1) % Self::ALL.len()]
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use yncorkit_audio::{Emphasis, Example, Manner};

    #[test]
    fn every_kind_keeps_working_in_every_size() {
        let manner = Manner {
            sensitivity: 100,
            smoothness: 0,
            delay: 0,
            emphasis: Emphasis::Even,
            is_calm: false,
            reads_notes: true,
        };
        for kind in Kind::ALL {
            for variant in 0..3 {
                let (mut visual, mut example) = (kind.create(), Example::default());
                for (width, height) in [(220., 44.), (1920., 60.), (80., 32.), (220., 44.)] {
                    for passed in [1. / 60., 1. / 15., 0.1] {
                        for _ in 0..40 {
                            example.step(passed, &manner);
                            let zoom = kind.zoom(height);
                            let stage = Stage {
                                width: width / zoom,
                                height: height / zoom,
                                passed,
                                variant,
                                is_calm: variant == 1,
                                words: "A song",
                                cover: None,
                            };
                            visual.step(example.sound(), &stage);
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn all_kinds_follow_each_other() {
        let mut kind = Kind::default();
        let turns = Kind::ALL.len();
        for _ in 0..turns {
            kind = kind.after();
        }
        assert_eq!(kind, Kind::default());
    }
}
