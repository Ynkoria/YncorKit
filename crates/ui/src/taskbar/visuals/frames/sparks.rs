use super::{Frame, Lap, follow};
use crate::taskbar::visuals::kit::{mix, unit};
use crate::taskbar::visuals::shape::Shape;
use crate::taskbar::visuals::{Ink, Pen, Tones, WHITE};
use std::f32::consts::PI;
use yncorkit_audio::Sound;

const ON_BEATS: u32 = 1;
const THIN: u32 = 2;
const KNOB: Ink = Ink { color: [0.098, 0.082, 0.11], alpha: 1. };

#[derive(Debug, Default)]
pub struct Sparks {
    levels: Vec<f32>,
    time: f32,
    beat: f32,
}

fn noise(arc: usize, knot: usize, moment: u32) -> f32 {
    let mix = [(arc as u32, 7_919), (knot as u32, 104_729), (moment, 1_299_709)];
    let start = mix.iter().fold(0_u32, |sum, (value, by)| sum.wrapping_add(value.wrapping_mul(*by)));
    let first = start.wrapping_mul(1_597_334_677);
    let second = (first ^ first >> 15).wrapping_mul(2_246_822_519);
    (second ^ second >> 13) as f32 / u32::MAX as f32 * 2. - 1.
}

impl Sparks {
    fn deep(&self, thread: usize, knot: usize, knots: usize, force: f32) -> f32 {
        let (moment, part) = (self.time as u32, self.time.fract());
        let part = part * part * (3. - 2. * part);
        let between = |knot: usize, later: u32| {
            mix(noise(thread, knot, moment + later), noise(thread, knot, moment + later + 1), part)
        };
        let shake = between(knot, 0) * 0.62 + between(knot >> 2, 9) * 0.5;
        let arch = (PI * unit(knot as f32 / knots as f32)).sin().max(0.).powf(0.6);
        (0.5 + shake * force * arch * 0.42).clamp(0.05, 0.95)
    }

    fn paint_branch(&self, arc: usize, knot: usize, from: [f32; 2], level: f32, ink: Ink, lap: &Lap, pen: &mut Pen) {
        let (rim, thick) = (lap.rim, lap.rim.thick);
        let side = if noise(arc, knot, self.time as u32) > 0. { 1. } else { -1. };
        let points = [[0., 0.], [0.28, 0.17], [0.42, 0.12], [0.75, 0.36]].map(|[ahead, aside]| {
            rim.spot(from[0] + ahead * thick, (from[1] + side * aside).clamp(0.04, 0.96) * thick)
        });
        pen.trace_round(&Shape::line_of(&points), thick * 0.045, ink.clear(0.75 * unit(level + self.beat * 0.5)));
    }
}

impl Frame for Sparks {
    fn step(&mut self, sound: &Sound, lap: &Lap) {
        let rim = lap.rim;
        let count = ((rim.long / (rim.thick * 8.) / 4.).round() as usize * 4).max(8);
        let is_playing = !sound.is_quiet();
        let speed = if is_playing { 6. } else { 3. };
        self.time = (self.time + lap.passed * lap.choose(speed, 2.2)) % 100_000.;
        self.beat = sound.beat.max(self.beat * (-lap.passed / 0.3).exp());
        self.levels.resize(count, 0.);
        for (place, level) in self.levels.iter_mut().enumerate() {
            let along = (place as f32 + 0.5) / count as f32 * rim.long;
            let wanted = if is_playing { 0.2 + 0.85 * sound.band(rim.height_of(along) * 0.9) } else { 0.06 };
            follow(level, wanted, lap.passed, [lap.choose(0.05, 0.5), lap.choose(0.2, 0.5)]);
        }
    }

    fn paint(&self, _: &Sound, lap: &Lap, tones: &Tones, pen: &mut Pen) {
        let (rim, thick, count) = (lap.rim, lap.rim.thick, self.levels.len().max(1));
        let (shift, each) = (rim.across() / 2., rim.long / count as f32);
        let knots = ((each / (thick * 0.42)).round() as usize).max(10);
        let is_thin = lap.variant == THIN;
        for (arc, level) in self.levels.iter().enumerate() {
            let quieter = if lap.variant == ON_BEATS { unit(self.beat * 1.5) + 0.08 } else { 1. };
            let level = level * quieter;
            let from = arc as f32 * each + shift;
            let (ink, force) = (tones.at(rim.height_of(from + each / 2.)), 0.35 + 0.75 * level);
            for thread in 0..if is_thin { 1 } else { 2 } {
                let force = force * if thread == 0 { 0.8 } else { 1.1 };
                let spots: Vec<_> = (0..=knots)
                    .map(|knot| [from + each * knot as f32 / knots as f32, self.deep(arc * 3 + thread, knot, knots, force)])
                    .collect();
                let points: Vec<_> = spots.iter().map(|[along, deep]| rim.spot(*along, deep * thick)).collect();
                let (line, fade) = (Shape::line_of(&points), if thread == 0 { 1. } else { 0.5 });
                if !is_thin {
                    pen.trace_round(&line, thick * 0.26 * (0.4 + level), ink.clear(0.13 * fade * unit(level * 2.)));
                }
                let width = if is_thin { 0.05 } else { 0.04 + 0.085 * level } * if thread == 0 { 1. } else { 0.7 };
                pen.trace_round(&line, thick * width, ink.light(0.2).clear((0.2 + 0.8 * unit(level * 1.3)) * fade));
                if thread == 0 && !is_thin {
                    pen.trace_round(&line, thick * 0.035 * (0.3 + level), WHITE.clear(0.75 * unit(level * 1.4)));
                    if level > 0.55 || self.beat > 0.45 {
                        for knot in [knots * 3 / 10, knots * 66 / 100] {
                            self.paint_branch(arc, knot, spots[knot], level, ink, lap, pen);
                        }
                    }
                }
            }
        }
        for (arc, level) in self.levels.iter().enumerate() {
            let at = rim.spot(arc as f32 * each + shift, thick / 2.);
            let level = level.max(self.levels[(arc + count - 1) % count]);
            pen.spot(at, thick * 0.17, KNOB);
            pen.ring([at[0], at[1], thick * 0.15], thick * 0.05, tones.0[1].light(0.25));
            pen.spot(at, thick * (0.05 + 0.04 * level), tones.0[0].light(0.6).clear(0.3 + 0.7 * unit(level)));
        }
    }
}
