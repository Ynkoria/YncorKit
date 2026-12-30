use super::manner::{Manner, ease};
use super::sound::{BANDS, NOTES, Sound};
use std::f32::consts::TAU;

const BEAT: f32 = 0.52;
const LENGTH: f32 = 48.;
const TUNE: [usize; 16] = [31, 27, 29, 24, 27, 22, 24, 19, 22, 24, 27, 29, 31, 34, 29, 27];

#[derive(Default)]
pub struct Example {
    sound: Sound,
    beats: usize,
}

impl Example {
    pub fn sound(&self) -> &Sound {
        &self.sound
    }

    pub fn step(&mut self, passed: f32, manner: &Manner) {
        self.sound.time += passed;
        let time = self.sound.time;
        let since = time % BEAT;
        let count = (time / BEAT) as usize;
        let drum = (-since * 7.).exp();
        let hat = (-(time % (BEAT / 2.)) * 16.).exp();
        let swell = 0.62 + 0.38 * (time * TAU / 11.).sin();
        let tune = TUNE[(time / (BEAT / 2.)) as usize % TUNE.len()];
        let strength = manner.strength();
        for (band, level) in self.sound.bands.iter_mut().enumerate() {
            let part = band as f32 / BANDS as f32;
            let low = drum * (-(part - 0.08).powi(2) * 90.).exp();
            let song = (-(part - 0.24 - tune as f32 * 0.009).powi(2) * 160.).exp() * 0.8;
            let high = hat * (-(part - 0.86).powi(2) * 60.).exp() * 0.75;
            let life = 0.2 + 0.16 * (time * 3.1 + band as f32 * 0.9).sin() * (time * 1.7 + band as f32 * 2.3).cos();
            let weight = manner.emphasis.weight(part);
            let wanted = (low.max(song).max(high) * swell + life * swell) * weight * strength;
            let wanted = wanted.clamp(0., 1.);
            let time = if wanted > *level { manner.rise() } else { manner.fall() };
            *level = ease(*level, wanted, passed, time);
        }
        self.sound.sum_up();
        let sway = 0.5 + 0.12 * (time * 1.3).sin();
        let loudness = (0.42 + 0.4 * drum) * swell * strength;
        self.sound.loudness = loudness.min(1.);
        let side = |share: f32| (loudness * share * 2.).clamp(0., 1.);
        self.sound.left = ease(self.sound.left, side(sway), passed, manner.needle());
        self.sound.right = ease(self.sound.right, side(1. - sway), passed, manner.needle());
        self.sound.beat *= (-passed / manner.beat_fall()).exp();
        self.sound.hit = 0.;
        let every = if manner.is_calm { 2 } else { 1 };
        if count != self.beats && count.is_multiple_of(every) {
            self.sound.hit = 0.9 * manner.beat_strength();
            self.sound.beat = self.sound.beat.max(self.sound.hit);
        }
        self.beats = count;
        for note in 0..NOTES {
            let is_played = note == tune || note == tune.saturating_sub(7) || note == TUNE[count / 4 % 4] - 12;
            let wanted = if is_played { 0.85 * strength.min(1.) } else { 0. };
            let time = if wanted > 0. { manner.rise() } else { manner.fall() };
            self.sound.notes[note] = ease(self.sound.notes[note], wanted, passed, time);
        }
        self.sound.place = Some(time % LENGTH / LENGTH);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Emphasis;

    #[test]
    fn the_example_moves_within_its_limits() {
        let manner = Manner {
            sensitivity: 100,
            smoothness: 10,
            delay: 0,
            emphasis: Emphasis::Bass,
            is_calm: false,
            reads_notes: true,
        };
        let mut example = Example::default();
        let mut hits = 0;
        for _ in 0..600 {
            example.step(1. / 30., &manner);
            let sound = example.sound();
            hits += usize::from(sound.hit > 0.);
            let levels = sound.bands.iter().chain(&sound.notes).chain([&sound.left, &sound.right]);
            assert!(levels.copied().all(|level| (0. ..=1.).contains(&level)));
        }
        assert!((30..45).contains(&hits));
    }
}
