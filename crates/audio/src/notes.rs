use super::fourier::Fourier;
use super::sound::NOTES;

const LENGTH: usize = 8192;
const LOWEST: f32 = 45.;
const FRESH: usize = 1024;
const EVERY: u32 = 2;

pub struct Notes {
    fourier: Fourier,
    found: [f32; NOTES],
    turn: u32,
}

impl Notes {
    pub fn new() -> Self {
        Self { fourier: Fourier::favoring_new(LENGTH, FRESH), found: [0.; NOTES], turn: 0 }
    }

    pub fn length(&self) -> usize {
        self.fourier.length()
    }

    pub fn is_due(&mut self) -> bool {
        self.turn = (self.turn + 1) % EVERY;
        self.turn == 1
    }

    pub fn read(&mut self, frames: &[[f32; 2]], pace: u32, loudest: f32) {
        self.fourier.read(frames);
        let step = pace as f32 / self.fourier.length() as f32;
        let mut levels = [0.; NOTES + 2];
        for (note, level) in levels.iter_mut().enumerate() {
            let tone = 440. * 2_f32.powf((LOWEST - 1. + note as f32 - 69.) / 12.);
            let at = (tone / step) as usize;
            *level = self.fourier.level(at).max(self.fourier.level(at + 1));
        }
        let most = levels.iter().copied().fold(0.0001, f32::max);
        for (note, found) in self.found.iter_mut().enumerate() {
            let [before, level, after] = [levels[note], levels[note + 1], levels[note + 2]];
            let is_peak = level >= before && level >= after;
            let clear = ((level / most - 0.16) * 1.35).clamp(0., 1.);
            *found = if is_peak { clear * (most / loudest * 3.).clamp(0., 1.) } else { 0. };
        }
    }

    pub fn found(&self) -> &[f32; NOTES] {
        &self.found
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::f32::consts::TAU;

    #[test]
    fn the_played_note_is_found() {
        let mut notes = Notes::new();
        let frames: Vec<_> = (0..LENGTH)
            .map(|step| [(TAU * 440. * step as f32 / 48_000.).sin() * 0.3; 2])
            .collect();
        notes.read(&frames, 48_000, 0.15);
        let loudest = (0..NOTES).max_by(|a, b| notes.found[*a].total_cmp(&notes.found[*b]));
        assert_eq!(loudest, Some(69 - LOWEST as usize));
    }

    #[test]
    fn a_chord_lights_only_its_own_keys() {
        for chord in [[50, 57, 62, 66], [60, 64, 67, 72], [57, 61, 64, 69]] {
            let mut notes = Notes::new();
            let tone = |note: i32, step: usize| {
                (TAU * 440. * 2_f32.powf((note - 69) as f32 / 12.) * step as f32 / 48_000.).sin() * 0.1
            };
            let frames: Vec<_> =
                (0..LENGTH).map(|step| [chord.iter().map(|note| tone(*note, step)).sum::<f32>(); 2]).collect();
            notes.read(&frames, 48_000, 0.1);
            let lit = (0..NOTES).filter(|note| notes.found[*note] > 0.4).map(|note| note as i32 + LOWEST as i32);
            assert_eq!(lit.collect::<Vec<_>>(), chord);
        }
    }
}
