use super::beat::Beat;
use super::fourier::Fourier;
use super::manner::{Manner, ease};
use super::notes::Notes;
use super::ring::Ring;
use super::sound::{BANDS, Sound};

const LENGTH: usize = 4096;
const LOWEST: f32 = 40.;
const RANGE: f32 = 350.;
const MEMORY: f32 = 9.;
const FAINTEST: f32 = 0.004;
const BASS: usize = 10;
const RECENT: usize = 1024;

pub struct Analyzer {
    fourier: Fourier,
    notes: Option<Notes>,
    frames: Vec<[f32; 2]>,
    raw: [f32; BANDS],
    loudest: f32,
    strongest: f32,
    beat: Beat,
    written: usize,
    sound: Sound,
}

impl Default for Analyzer {
    fn default() -> Self {
        Self {
            fourier: Fourier::new(LENGTH),
            notes: None,
            frames: Vec::new(),
            raw: [0.; BANDS],
            loudest: 0.05,
            strongest: 0.01,
            beat: Beat::default(),
            written: 0,
            sound: Sound::default(),
        }
    }
}

impl Analyzer {
    pub fn sound(&self) -> &Sound {
        &self.sound
    }

    pub fn set_place(&mut self, place: Option<f32>) {
        self.sound.place = place;
    }

    pub fn step(&mut self, ring: &Ring, passed: f32, manner: &Manner) {
        if manner.reads_notes != self.notes.is_some() {
            self.notes = manner.reads_notes.then(Notes::new);
            self.sound.notes.fill(0.);
        }
        let needed = self.notes.as_ref().map_or(LENGTH, Notes::length);
        self.frames.resize(needed, [0.; 2]);
        let written = ring.written();
        let is_heard = written != self.written;
        self.written = written;
        let pace = ring.copy(&mut self.frames, manner.delay as f32 / 1000.);
        let is_heard = is_heard && self.frames[needed - LENGTH..].iter().any(|frame| *frame != [0.; 2]);
        self.sound.time += passed;
        self.read_bands(is_heard.then_some(pace), passed, manner);
        self.read_sides(is_heard, passed, manner);
        let bass = is_heard.then(|| self.raw[..BASS].iter().sum::<f32>() / BASS as f32);
        self.beat.read(&mut self.sound, bass, self.loudest, passed, manner);
        self.read_notes(is_heard.then_some(pace), passed, manner);
    }

    fn read_bands(&mut self, pace: Option<u32>, passed: f32, manner: &Manner) {
        if let Some(pace) = pace {
            let start = self.frames.len() - LENGTH;
            self.fourier.read(&self.frames[start..]);
            let step = pace as f32 / LENGTH as f32;
            let edge = |band: usize| LOWEST * RANGE.powf(band as f32 / BANDS as f32) / step;
            for band in 0..BANDS {
                let (first, last) = (edge(band), edge(band + 1));
                let level = if last - first < 1.4 {
                    self.fourier.level_between(first.midpoint(last))
                } else {
                    let places = first.round() as usize..=last as usize;
                    places.map(|at| self.fourier.level(at)).fold(0., f32::max)
                };
                self.raw[band] = level * (0.42 + 5.2 * (band as f32 / BANDS as f32).powf(1.35));
            }
            let most = self.raw.iter().copied().fold(0., f32::max);
            self.loudest = most.max(self.loudest * (-passed / MEMORY).exp()).max(FAINTEST);
        }
        for (band, level) in self.sound.bands.iter_mut().enumerate() {
            let wanted = if pace.is_some() {
                let weight = manner.emphasis.weight(band as f32 / BANDS as f32);
                let level = (self.raw[band] / self.loudest).powf(0.62);
                (level * weight * manner.strength() * 1.02).clamp(0., 1.)
            } else {
                0.
            };
            let time = if wanted > *level { manner.rise() } else { manner.fall() };
            *level = ease(*level, wanted, passed, time);
        }
        self.sound.sum_up();
    }

    fn read_sides(&mut self, is_heard: bool, passed: f32, manner: &Manner) {
        let mut sides = [0.; 2];
        if is_heard {
            for frame in &self.frames[self.frames.len() - RECENT..] {
                sides[0] += frame[0] * frame[0];
                sides[1] += frame[1] * frame[1];
            }
            sides = sides.map(|sum: f32| (sum / RECENT as f32).sqrt());
        }
        let most = sides[0].max(sides[1]);
        self.strongest = most.max(self.strongest * (-passed / MEMORY).exp()).max(0.01);
        let level = |side: f32| (side / self.strongest * 0.92 * manner.strength()).clamp(0., 1.);
        self.sound.left = ease(self.sound.left, level(sides[0]), passed, manner.needle());
        self.sound.right = ease(self.sound.right, level(sides[1]), passed, manner.needle());
        self.sound.loudness = level(sides[0].midpoint(sides[1]));
    }

    fn read_notes(&mut self, pace: Option<u32>, passed: f32, manner: &Manner) {
        let Some(notes) = &mut self.notes else {
            return;
        };
        if let Some(pace) = pace
            && notes.is_due()
        {
            notes.read(&self.frames, pace, self.loudest);
        }
        let strength = (manner.strength() * 1.2).min(1.);
        for (level, found) in self.sound.notes.iter_mut().zip(notes.found()) {
            let wanted = if pace.is_some() { found * strength } else { 0. };
            let time = if wanted > *level { manner.rise() } else { manner.fall() };
            *level = ease(*level, wanted, passed, time);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Emphasis;
    use std::f32::consts::TAU;

    const MANNER: Manner = Manner {
        sensitivity: 50,
        smoothness: 45,
        delay: 0,
        emphasis: Emphasis::Even,
        is_calm: false,
        reads_notes: false,
    };
    const PASSED: f32 = 1. / 30.;

    fn play(analyzer: &mut Analyzer, ring: &Ring, manner: &Manner, seconds: f32, sound: impl Fn(f32) -> [f32; 2]) -> Vec<f32> {
        let mut hits = Vec::new();
        for turn in 0..(seconds * 30.) as usize {
            ring.add((0..1600).map(|step| sound((turn * 1600 + step) as f32 / 48_000.)));
            analyzer.step(ring, PASSED, manner);
            if analyzer.sound().hit > 0. {
                hits.push(turn as f32 / 30.);
            }
        }
        hits
    }

    #[test]
    fn low_and_high_tones_light_their_own_bands() {
        let highest = |tone: f32| {
            let (mut analyzer, ring) = (Analyzer::default(), Ring::default());
            play(&mut analyzer, &ring, &MANNER, 1., |time| [(TAU * tone * time).sin() * 0.3; 2]);
            let bands = analyzer.sound().bands;
            (0..BANDS).max_by(|a, b| bands[*a].total_cmp(&bands[*b])).unwrap_or_default()
        };
        assert!(highest(60.) < 6 && (22..30).contains(&highest(1000.)) && highest(9000.) > 42);
    }

    #[test]
    fn quiet_and_loud_music_look_alike() {
        let level = |loudness: f32| {
            let (mut analyzer, ring) = (Analyzer::default(), Ring::default());
            play(&mut analyzer, &ring, &MANNER, 20., |time| [(TAU * 200. * time).sin() * loudness; 2]);
            analyzer.sound().bands.iter().copied().fold(0., f32::max)
        };
        assert!((level(0.05) - level(0.8)).abs() < 0.1);
    }

    #[test]
    fn beats_are_counted_and_calm_is_softer() {
        let drum = |time: f32| [(TAU * 55. * time).sin() * (-(time % 0.5) * 14.).exp() * 0.6; 2];
        let (mut analyzer, ring) = (Analyzer::default(), Ring::default());
        let hits = play(&mut analyzer, &ring, &MANNER, 6., drum);
        assert!((9..=13).contains(&hits.len()), "{hits:?}");
        let calm = Manner { is_calm: true, ..MANNER };
        let (mut analyzer, ring) = (Analyzer::default(), Ring::default());
        let hits = play(&mut analyzer, &ring, &calm, 6., drum);
        assert!(hits.windows(2).all(|pair| pair[1] - pair[0] > 0.5), "{hits:?}");
        assert!(analyzer.sound().bands.iter().all(|level| *level <= 0.66));
    }

    #[test]
    fn everything_rests_after_the_music() {
        let (mut analyzer, ring) = (Analyzer::default(), Ring::default());
        let manner = Manner { reads_notes: true, ..MANNER };
        play(&mut analyzer, &ring, &manner, 1., |time| [(TAU * 440. * time).sin() * 0.4; 2]);
        assert!(!analyzer.sound().is_quiet());
        for _ in 0..240 {
            analyzer.step(&ring, PASSED, &manner);
        }
        assert!(analyzer.sound().is_quiet());
    }

    #[test]
    fn a_played_note_lights_up_at_once() {
        for tone in [130.81, 261.63, 440., 880.] {
            let (mut analyzer, ring) = (Analyzer::default(), Ring::default());
            let manner = Manner { reads_notes: true, sensitivity: 100, smoothness: 0, ..MANNER };
            let mut lit = None;
            for turn in 0..90 {
                let from = turn as f32 / 60.;
                ring.add((0..800).map(|step| {
                    let time = from + step as f32 / 48_000.;
                    let last = if time < 1. { 98. } else { tone };
                    [(TAU * last * time).sin() * 0.3; 2]
                }));
                analyzer.step(&ring, 1. / 60., &manner);
                let note = (12. * (tone / 440_f32).log2()).round() as i32 + 24;
                if from >= 1. && lit.is_none() && analyzer.sound().notes[note as usize] > 0.4 {
                    lit = Some(from + 1. / 60. - 1.);
                }
            }
            assert!(lit.is_some_and(|late| late < 0.07), "{tone} {lit:?}");
        }
    }

    #[test]
    fn each_speaker_has_its_own_level() {
        let (mut analyzer, ring) = (Analyzer::default(), Ring::default());
        play(&mut analyzer, &ring, &MANNER, 1., |time| [(TAU * 300. * time).sin() * 0.4, 0.]);
        assert!(analyzer.sound().left > 0.7 && analyzer.sound().right < 0.01);
    }
}
