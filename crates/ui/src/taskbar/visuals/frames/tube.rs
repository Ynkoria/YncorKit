use super::{Frame, Lap, follow, newest};
use crate::taskbar::visuals::kit::unit;
use crate::taskbar::visuals::shape::Shape;
use crate::taskbar::visuals::{Ink, Pen, Tones};
use yncorkit_audio::Sound;

const DOUBLE: u32 = 1;
const WHOLE: u32 = 2;
const HOLDER: Ink = Ink { color: [0.09, 0.078, 0.102], alpha: 1. };

#[derive(Debug, Default)]
pub struct Tube {
    levels: Vec<f32>,
    waves: Vec<(f32, f32)>,
}

impl Frame for Tube {
    fn step(&mut self, sound: &Sound, lap: &Lap) {
        if sound.hit > 0. {
            self.waves.push((0., sound.hit));
        }
        self.waves.iter_mut().for_each(|wave| wave.0 += lap.passed / lap.choose(1.5, 3.));
        self.waves.retain(|wave| wave.0 < 1.15);
        newest(&mut self.waves, 6);
        let count = if lap.variant == WHOLE { 28 } else { 14 };
        self.levels.resize(count * 2, 0.);
        for (place, level) in self.levels.iter_mut().enumerate() {
            let part = ((place % count) as f32 + 0.5) / count as f32;
            let force = |(age, force): &(f32, f32)| 0.5 * force * (-((part - age) * count as f32 / 2.6).powi(2)).exp();
            let wanted = unit(0.22 + 0.62 * sound.band(part * 0.9) + self.waves.iter().map(force).sum::<f32>());
            follow(level, wanted, lap.passed, [lap.choose(0.05, 0.4), lap.choose(0.22, 0.4)]);
        }
    }

    fn paint(&self, _: &Sound, lap: &Lap, tones: &Tones, pen: &mut Pen) {
        let (rim, thick, count) = (lap.rim, lap.rim.thick, self.levels.len() / 2);
        let (is_whole, is_double) = (lap.variant == WHOLE, lap.variant == DOUBLE);
        let gap = if is_whole { 0. } else { thick * 0.2 };
        for (place, level) in self.levels.iter().copied().enumerate() {
            let (step, side) = (place % count, if place < count { 1. } else { -1. });
            let [from, to] = [step, step + 1].map(|step| rim.from_below(step as f32 / count as f32, side));
            let steps = rim.steps(from.min(to) + gap, from.max(to) - gap, 40.);
            let lines: &[f32] = if is_double { &[0.3, 0.68] } else { &[0.5] };
            for (line, deep) in lines.iter().enumerate() {
                let part = if is_double { line as f32 * 0.85 + 0.05 } else { (step as f32 + 0.5) / count as f32 };
                let (ink, wide) = (tones.at(part), if is_double { 0.72 } else { 1. } * thick);
                let shape = rim.line(&steps, |_| thick * deep);
                let mut stroke = |width: f32, ink: Ink| {
                    if is_whole { pen.trace(&shape, width * wide, ink) } else { pen.trace_round(&shape, width * wide, ink) }
                };
                if !is_whole {
                    stroke(0.3, HOLDER.clear(0.4));
                }
                stroke(0.58, ink.clear(0.05 + 0.11 * level));
                stroke(0.36, ink.clear(0.07 + 0.2 * level));
                stroke(0.17, ink.clear(0.28 + 0.72 * level));
                stroke(0.065, ink.light(0.35 + 0.5 * level).clear(0.35 + 0.65 * level));
            }
            if is_whole {
                continue;
            }
            let tall = thick * if is_double { 0.58 } else { 0.34 };
            for along in [from + side * gap * 0.55, to - side * gap * 0.55] {
                pen.put(rim, along, thick * 0.5, |pen| {
                    pen.rect([-thick * 0.055, -tall / 2., thick * 0.11, tall], thick * 0.03, HOLDER);
                    let mut shine = Shape::default();
                    shine.points(&[[-thick * 0.04, -tall / 2.], [-thick * 0.04, tall / 2.]]);
                    pen.trace(&shine, thick * 0.03, tones.0[1].light(0.4).clear(0.35));
                });
            }
        }
    }
}
