use crate::taskbar::scene::{Scene, Step};
use crate::taskbar::settings::MusicStyle;
use crate::taskbar::visuals::{Cover, Kind};
use gpui::{IntoElement, SharedString};
use std::time::{Duration, Instant};
use yncorkit_audio::{Analyzer, Ear};

const LONGEST_STEP: f32 = 0.12;
const REST: Duration = Duration::from_millis(3500);
const RESTING_LOOK: Duration = Duration::from_millis(500);

pub struct Music {
    ear: Ear,
    analyzer: Analyzer,
    scene: Scene,
    last_step: Instant,
    last_sound: Instant,
}

impl Music {
    pub fn new(kind: Kind, heard: impl Fn() + Send + 'static) -> Self {
        Self {
            ear: Ear::open(heard),
            analyzer: Analyzer::default(),
            scene: Scene::new(kind),
            last_step: Instant::now(),
            last_sound: Instant::now(),
        }
    }

    pub fn is_heard(&self) -> bool {
        self.last_sound.elapsed() < REST
    }

    pub fn woke(&mut self) {
        self.last_sound = Instant::now();
    }

    pub fn pause(&self, style: &MusicStyle, saves_power: bool) -> Duration {
        if self.is_heard() {
            Duration::from_secs_f32(1. / style.used_rate(saves_power) as f32)
        } else {
            RESTING_LOOK
        }
    }

    pub fn step(
        &mut self,
        style: &MusicStyle,
        kind: Kind,
        tones: [u32; 3],
        place: Option<f32>,
        saves_power: bool,
    ) {
        let passed = self.last_step.elapsed().as_secs_f32().min(LONGEST_STEP);
        self.last_step = Instant::now();
        let manner = style.manner(kind, saves_power);
        self.analyzer.set_place(place);
        self.analyzer.step(self.ear.ring(), passed, &manner);
        if !self.analyzer.sound().is_quiet() {
            self.last_sound = Instant::now();
        }
        let (variant, drift) = (style.variant_of(kind), style.color_pace());
        let step = Step { kind, variant, tones, passed: passed * style.pace(), drift, is_calm: manner.is_calm };
        self.scene.step(self.analyzer.sound(), step);
    }

    pub fn tell(&self, words: SharedString, cover: Option<Cover>) {
        self.scene.tell(words, cover);
    }

    pub fn canvas(&self, style: &MusicStyle, kind: Kind) -> impl IntoElement + use<> {
        self.scene.canvas(self.analyzer.sound(), style.variant_of(kind))
    }
}
