use super::{Ink, Pen, Stage, Tones, Visual};
use yncorkit_audio::{NOTES, Sound};

const WHITE: [usize; 7] = [0, 1, 3, 5, 7, 8, 10];
const WHITE_NOTES: usize = NOTES / 12 * WHITE.len();
const SLIMNESS: f32 = 5.2;
const ROOM: f32 = 3.;
const BLACK_LENGTH: f32 = 0.6;
const BLACK_WIDTH: f32 = 0.6;
const EVERY: f32 = 0.07;
const RISE: f32 = 26.;
const MOST: usize = 140;

#[derive(Default)]
pub struct Piano {
    rising: Vec<Rising>,
    waited: f32,
}

struct Rising {
    note: usize,
    y: f32,
    strength: f32,
}

struct Keyboard {
    step: f32,
    whites: usize,
}

struct Key {
    note: usize,
    x: f32,
    width: f32,
}

impl Keyboard {
    fn new(stage: &Stage) -> Self {
        let slim = (stage.height - 2. * ROOM).max(1.) / SLIMNESS;
        let whites = (stage.width / slim).round().max(1.);
        Self { step: stage.width / whites, whites: whites as usize }
    }

    fn whites(&self) -> impl Iterator<Item = Key> + use<> {
        let step = self.step;
        (0..self.whites).map(move |place| {
            let place_in_notes = place % WHITE_NOTES;
            let note = place_in_notes / WHITE.len() * 12 + WHITE[place_in_notes % WHITE.len()];
            Key { note, x: place as f32 * step, width: step }
        })
    }

    fn blacks(&self) -> impl Iterator<Item = Key> + use<> {
        let (width, last) = (self.step * BLACK_WIDTH, self.whites - 1);
        self.whites().take(last).filter(|key| !WHITE.contains(&((key.note + 1) % 12))).map(move |key| Key {
            note: key.note + 1,
            x: key.x + key.width - width / 2.,
            width,
        })
    }
}

impl Visual for Piano {
    fn step(&mut self, sound: &Sound, stage: &Stage) {
        self.waited += stage.passed;
        if stage.variant != 2 {
            return self.rising.clear();
        }
        if self.waited > EVERY {
            self.waited = 0.;
            let played = sound.notes.iter().enumerate().filter(|(_, level)| **level > 0.4);
            self.rising.extend(played.map(|(note, level)| Rising { note, y: stage.height, strength: *level }));
        }
        self.rising.retain_mut(|note| {
            note.y -= stage.passed * RISE;
            note.y > -3.
        });
        let extra = self.rising.len().saturating_sub(MOST);
        self.rising.drain(..extra);
    }

    fn paint(&self, sound: &Sound, stage: &Stage, tones: &Tones, pen: &mut Pen) {
        let (height, keyboard) = (stage.height, Keyboard::new(stage));
        let tone = |note: usize| tones.at(note as f32 / NOTES as f32);
        if stage.variant == 2 {
            for key in keyboard.whites().chain(keyboard.blacks()) {
                for note in self.rising.iter().filter(|rising| rising.note == key.note) {
                    let alpha = (note.y / height).clamp(0., 1.) * note.strength;
                    pen.rect([key.x + 0.5, note.y - 2., key.width - 1., 3.], 1.5, tone(key.note).clear(alpha));
                }
            }
            return pen.rect([0., height - 2., stage.width, 1.5], 0., tones.0[1].clear(0.5));
        }
        let tall = height - 2. * ROOM;
        let mut press = |key: Key, plain: Ink, tall: f32| {
            let level = sound.notes[key.note];
            let area = [key.x + 0.4, ROOM, key.width - 0.8, tall];
            if stage.variant == 1 {
                let lit = (level * 1.4).min(1.);
                let alpha = plain.alpha + (1. - plain.alpha) * level;
                return pen.rect(area, 1.4, plain.mix(tone(key.note), lit).clear(alpha));
            }
            pen.rect(area, 1.4, plain);
            if level > 0.05 {
                let light = tall * (0.3 + 0.7 * level).min(1.);
                let area = [area[0], ROOM + tall - light, area[2], light];
                pen.fading(area, 1.4, tone(key.note).clear(0.), tone(key.note).clear((level * 1.4).min(1.)));
            }
        };
        for key in keyboard.whites() {
            press(key, Ink::from(0xd6cec8).clear(0.32), tall);
        }
        for key in keyboard.blacks() {
            press(key, Ink::from(0x221e1f), tall * BLACK_LENGTH);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn keyboard(width: f32, height: f32) -> Keyboard {
        Keyboard::new(&Stage { width, height, passed: 0., variant: 0, is_calm: false, words: "", cover: None })
    }

    #[test]
    fn keys_stay_slim_in_every_size() {
        for (width, height) in [(1920., 48.), (3840., 48.), (1920., 96.), (600., 32.)] {
            let keyboard = keyboard(width, height);
            let slimness = (height - 2. * ROOM) / keyboard.step;
            assert!((slimness - SLIMNESS).abs() < 0.2, "{width} {height} {slimness}");
        }
        assert!(keyboard(3840., 48.).whites > keyboard(1920., 48.).whites);
    }

    #[test]
    fn every_note_has_a_key_and_black_keys_stay_inside() {
        let keyboard = keyboard(1920., 48.);
        let blacks: Vec<Key> = keyboard.blacks().collect();
        assert!(blacks.iter().all(|key| !WHITE.contains(&(key.note % 12)) && key.x + key.width <= 1920.));
        let known: Vec<usize> = keyboard.whites().chain(blacks).map(|key| key.note).collect();
        assert!((0..NOTES).all(|note| known.contains(&note)));
    }
}
