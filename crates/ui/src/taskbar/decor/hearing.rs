use crate::taskbar::palettes::palette;
use crate::taskbar::settings::{AtRest, MusicStyle, Tint};
use crate::taskbar::visuals::Tones;
use std::time::{Duration, Instant};
use yncorkit_audio::{Analyzer, Ear, Sound};

const COLOR_TIME: f32 = 0.6;
const LONGEST_STEP: f32 = 0.12;
const REST: Duration = Duration::from_secs(3);
const QUIET: f32 = 1.;
const FADING: f32 = 1.6;

pub struct Colors {
    tones: Tones,
    turn: f32,
}

impl Default for Colors {
    fn default() -> Self {
        Self { tones: Tones::new(palette(Tint::Sunset)), turn: 0. }
    }
}

impl Colors {
    pub fn step(&mut self, wanted: [u32; 3], music: &MusicStyle, passed: f32) -> Tones {
        let drift = music.color_pace();
        self.turn = if drift > 0. { (self.turn + drift * passed).fract() } else { 0. };
        let part = 1. - (-passed / COLOR_TIME).exp();
        self.tones = self.tones.mix(&Tones::new(wanted).turned(self.turn), part);
        self.tones
    }
}

pub struct Hearing {
    analyzer: Analyzer,
    last_step: Instant,
    last_sound: Instant,
}

impl Default for Hearing {
    fn default() -> Self {
        Self { analyzer: Analyzer::default(), last_step: Instant::now(), last_sound: Instant::now() }
    }
}

impl Hearing {
    pub fn step(&mut self, ear: &Ear, music: &MusicStyle, place: Option<f32>, saves_power: bool) -> f32 {
        let passed = self.last_step.elapsed().as_secs_f32().min(LONGEST_STEP);
        self.last_step = Instant::now();
        self.analyzer.set_place(place);
        self.analyzer.step(ear.ring(), passed, &music.manner(music.kind, saves_power));
        if !self.sound().is_quiet() {
            self.woke();
        }
        passed
    }

    pub fn sound(&self) -> &Sound {
        self.analyzer.sound()
    }

    pub fn woke(&mut self) {
        self.last_sound = Instant::now();
    }

    pub fn is_heard(&self) -> bool {
        self.last_sound.elapsed() < REST
    }

    pub fn presence(&self, at_rest: AtRest) -> f32 {
        presence(self.last_sound.elapsed().as_secs_f32(), at_rest)
    }
}

fn presence(quiet: f32, at_rest: AtRest) -> f32 {
    if at_rest == AtRest::Stay { 1. } else { (1. - (quiet - QUIET) / FADING).clamp(0., 1.) }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn silence_slowly_clears_the_screen() {
        assert_eq!(presence(0.5, AtRest::Hide), 1.);
        assert!((presence(1.8, AtRest::Hide) - 0.5).abs() < 0.01);
        assert_eq!(presence(4., AtRest::Hide), 0.);
        assert_eq!(presence(400., AtRest::Stay), 1.);
        assert!(REST.as_secs_f32() > QUIET + FADING);
    }
}
