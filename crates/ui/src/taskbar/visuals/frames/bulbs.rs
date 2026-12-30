use super::{Frame, Lap, follow};
use crate::taskbar::visuals::kit::{near, unit};
use crate::taskbar::visuals::{Ink, Pen, Tones, WHITE};
use yncorkit_audio::Sound;

const FROM_SIDES: u32 = 1;

#[derive(Debug, Default)]
pub struct Bulbs {
    levels: Vec<f32>,
    turn: f32,
    beats: f32,
    shown: f32,
}

impl Frame for Bulbs {
    fn step(&mut self, sound: &Sound, lap: &Lap) {
        let (rim, passed) = (lap.rim, lap.passed);
        let count = ((rim.long / (rim.thick * 1.02) / 8.).round() as usize).max(1) * 8;
        let force = if sound.is_quiet() { 0.12 } else { 0.5 + sound.power };
        self.turn = (self.turn + passed * lap.choose(1.1, 0.5) * force).rem_euclid(1.);
        if sound.hit > 0. {
            self.beats += lap.choose(1., 0.4);
        }
        self.shown = near(self.shown, self.beats, passed, 0.13);
        if self.shown > 64. {
            (self.shown, self.beats) = (self.shown - 64., self.beats - 64.);
        }
        self.levels.resize(count, 0.);
        for (place, level) in self.levels.iter_mut().enumerate() {
            let along = (place as f32 + 0.5) / count as f32 * rim.long;
            let wanted = match lap.variant {
                0 => {
                    let away = (place as f32 / 8. - self.turn - self.shown * 0.5).rem_euclid(1.);
                    0.1 + (0.25 + 0.75 * unit(sound.power * 1.7)) * unit(1. - away.min(1. - away) * 4.2)
                }
                FROM_SIDES => {
                    let half = ((along - rim.across() / 2. - rim.long / 2.) / rim.long).rem_euclid(1.);
                    let side = if half < 0.5 { sound.left } else { sound.right };
                    0.08 + 0.92 * unit((side * 1.05 - rim.height_of(along)) * 9. + 0.5)
                }
                _ => 0.14 + 0.86 * sound.band(((place * 7) % count) as f32 / count as f32 * 0.95).powf(1.2),
            };
            follow(level, wanted, passed, [lap.choose(0.07, 0.45), lap.choose(0.24, 0.45)]);
        }
    }

    fn paint(&self, _: &Sound, lap: &Lap, tones: &Tones, pen: &mut Pen) {
        let (rim, thick) = (lap.rim, lap.rim.thick);
        for deep in [0.1, 0.9] {
            pen.trace(&rim.rail(deep), thick * 0.045, tones.0[1].toward(0x3c2e2c, 0.45).clear(0.85));
        }
        for (place, level) in self.levels.iter().enumerate() {
            let along = (place as f32 + 0.5) / self.levels.len() as f32 * rim.long;
            let at = rim.spot(along, thick / 2.);
            let ink = tones.at(match lap.variant {
                0 => 0.15 + 0.7 * rim.shade_of(along),
                FROM_SIDES => rim.height_of(along),
                _ => 0.2,
            });
            pen.spot(at, thick * 0.47, ink.clear(0.16 * level));
            pen.spot(at, thick * 0.36, ink.clear(0.24 * level));
            pen.spot(at, thick * 0.26, Ink::from(0x1b1718));
            pen.spot(at, thick * 0.21, Ink::from(0x403636).mix(ink, 0.35).mix(ink.light(0.35), *level));
            let shine = [at[0] - thick * 0.06, at[1] - thick * 0.07];
            pen.spot(shine, thick * (0.045 + 0.05 * level), WHITE.clear(0.22 + 0.7 * level));
        }
    }
}
