use std::f32::consts::TAU;

pub const PACE: u32 = 48_000;
const RISE: f32 = 0.003;
const FALL: f32 = 0.02;
const OVERTONES: [(f32, f32, f32); 3] = [(1., 1., 1.), (2., 0.28, 1.8), (3.01, 0.09, 3.)];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Cue {
    Open,
    Move,
    Choose,
    Done,
    Problem,
    Blocked,
}

struct Note {
    start: f32,
    length: f32,
    from: f32,
    to: f32,
    decay: f32,
    gain: f32,
}

const fn note(start: f32, length: f32, pitch: [f32; 2], decay: f32, gain: f32) -> Note {
    Note { start, length, from: pitch[0], to: pitch[1], decay, gain }
}

const OPEN: [Note; 2] = [
    note(0., 0.2, [392., 587.3], 16., 0.34),
    note(0.045, 0.22, [880., 880.], 18., 0.2),
];
const MOVE: [Note; 1] = [note(0., 0.045, [1_174.7, 1_108.7], 90., 0.16)];
const CHOOSE: [Note; 2] = [
    note(0., 0.1, [587.3, 587.3], 34., 0.32),
    note(0.035, 0.17, [880., 880.], 24., 0.34),
];
const DONE: [Note; 3] = [
    note(0., 0.22, [587.3, 587.3], 15., 0.28),
    note(0.085, 0.24, [740., 740.], 14., 0.28),
    note(0.17, 0.42, [880., 880.], 9., 0.32),
];
const PROBLEM: [Note; 2] = [
    note(0., 0.2, [392., 392.], 15., 0.38),
    note(0.13, 0.34, [293.7, 277.2], 10., 0.42),
];
const BLOCKED: [Note; 2] = [
    note(0., 0.09, [246.9, 207.7], 38., 0.55),
    note(0.11, 0.12, [246.9, 196.], 34., 0.55),
];

impl Cue {
    fn notes(self) -> &'static [Note] {
        match self {
            Self::Open => &OPEN,
            Self::Move => &MOVE,
            Self::Choose => &CHOOSE,
            Self::Done => &DONE,
            Self::Problem => &PROBLEM,
            Self::Blocked => &BLOCKED,
        }
    }

    pub fn sound(self) -> Vec<f32> {
        let notes = self.notes();
        let length = notes.iter().map(|note| note.start + note.length).fold(0., f32::max);
        let mut sound = vec![0.; (length * PACE as f32) as usize];
        for note in notes {
            note.add_to(&mut sound);
        }
        sound
    }
}

impl Note {
    fn add_to(&self, sound: &mut [f32]) {
        let start = (self.start * PACE as f32) as usize;
        let count = (self.length * PACE as f32) as usize;
        let mut turn = 0.;
        for (index, sample) in sound.iter_mut().skip(start).take(count).enumerate() {
            let time = index as f32 / PACE as f32;
            let pitch = self.from + (self.to - self.from) * (time / self.length * 3.).min(1.);
            turn = (turn + pitch / PACE as f32) % 100.;
            let edge = (time / RISE).min((self.length - time) / FALL).clamp(0., 1.);
            let tone: f32 = OVERTONES
                .iter()
                .map(|(part, share, speed)| {
                    share * (turn * part * TAU).sin() * (-time * self.decay * speed).exp()
                })
                .sum();
            *sample += tone * edge * self.gain;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const ALL: [Cue; 6] =
        [Cue::Open, Cue::Move, Cue::Choose, Cue::Done, Cue::Problem, Cue::Blocked];

    #[test]
    fn every_sound_is_short_and_never_too_loud() {
        for cue in ALL {
            let sound = cue.sound();
            let peak = sound.iter().fold(0_f32, |peak, sample| peak.max(sample.abs()));
            assert!(sound.len() < PACE as usize * 6 / 10, "{cue:?} lasts {}", sound.len());
            assert!((0.1..0.7).contains(&peak), "{cue:?} has peak {peak}");
        }
    }

    #[test]
    fn every_sound_starts_and_ends_without_a_click() {
        for cue in ALL {
            let sound = cue.sound();
            let step = sound.windows(2).map(|pair| (pair[1] - pair[0]).abs()).fold(0., f32::max);
            assert!(sound.first().is_some_and(|sample| sample.abs() < 0.001), "{cue:?}");
            assert!(sound.last().is_some_and(|sample| sample.abs() < 0.01), "{cue:?}");
            assert!(step < 0.08, "{cue:?} jumps {step}");
        }
    }
}
