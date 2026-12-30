use super::{Pen, Stage, Tones, Visual};
use yncorkit_audio::Sound;

const STEP: f32 = 2.;
const USUAL: f32 = 300.;

#[derive(Default)]
pub struct Heartbeat {
    beats: Vec<Beat>,
}

struct Beat {
    age: f32,
    strength: f32,
}

impl Heartbeat {
    fn height(&self, at: f32, width: f32) -> f32 {
        let sharp = 14. * (width / USUAL).sqrt();
        self.beats
            .iter()
            .map(|beat| {
                let away = (at - beat.age) * sharp;
                let bump = |middle: f32, tight: f32| (-(away - middle).powi(2) * tight).exp();
                let shape = bump(0., 7.) - 0.55 * bump(-0.75, 8.) - 0.32 * bump(0.7, 9.);
                beat.strength * (1. - beat.age.powi(2)) * shape
            })
            .sum()
    }
}

impl Visual for Heartbeat {
    fn step(&mut self, sound: &Sound, stage: &Stage) {
        if sound.hit > 0. {
            self.beats.push(Beat { age: 0., strength: sound.hit });
        }
        let life = if stage.is_calm { 2.1 } else { 1.15 };
        self.beats.retain_mut(|beat| {
            beat.age += stage.passed / life;
            beat.age < 1.
        });
    }

    fn paint(&self, sound: &Sound, stage: &Stage, tones: &Tones, pen: &mut Pen) {
        let (width, height) = (stage.width, stage.height);
        let from_left = stage.variant == 1;
        let count = (width / STEP) as usize;
        let mut draw = |middle: f32, way: f32, alpha: f32| {
            let points: Vec<_> = (0..=count)
                .map(|step| {
                    let x = step as f32 * STEP;
                    let part = x / width;
                    let at = if from_left { part } else { (part - 0.5).abs() * 2. };
                    let tremble = (x * 0.12 + sound.time * 6.).sin() * sound.middle * 1.6;
                    [x, middle - way * self.height(at, width) * height * 0.42 + tremble]
                })
                .collect();
            pen.line(&points, 2., tones.0[0].clear(alpha), tones.0[2].clear(alpha));
        };
        let middle = if stage.variant == 2 {
            draw(height * 0.42, 1., 1.);
            draw(height * 0.58, -1., 0.6);
            height * 0.42
        } else {
            draw(height * 0.55, 1., 1.);
            height * 0.55
        };
        for beat in &self.beats {
            let y = middle - self.height(beat.age, width) * height * 0.42;
            let ink = tones.0[0].clear(1. - beat.age);
            if from_left {
                pen.dot(beat.age * width, y, 2.6, ink);
            } else {
                pen.dot(width / 2. * (1. - beat.age), y, 2.4, ink);
                pen.dot(width / 2. * (1. + beat.age), y, 2.4, ink);
            }
        }
    }
}
