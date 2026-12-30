use super::{Pen, Stage, Tones, Visual};
use std::f32::consts::{PI, TAU};
use yncorkit_audio::Sound;

const SLICES: [usize; 3] = [8, 6, 12];
const BENDS: usize = 7;

#[derive(Default)]
pub struct Wheel {
    turn: f32,
    rings: Vec<Ring>,
}

struct Ring {
    age: f32,
    strength: f32,
}

fn arc(center: [f32; 2], radius: f32, from: f32, to: f32) -> impl Iterator<Item = [f32; 2]> {
    (0..=BENDS).map(move |step| {
        let angle = from + (to - from) * step as f32 / BENDS as f32;
        [center[0] + angle.cos() * radius, center[1] + angle.sin() * radius]
    })
}

impl Visual for Wheel {
    fn step(&mut self, sound: &Sound, stage: &Stage) {
        let pace = if stage.is_calm { 0.12 } else { 0.3 };
        self.turn = (self.turn + stage.passed * pace * (0.4 + sound.power)) % TAU;
        if sound.hit > 0. {
            self.rings.push(Ring { age: 0., strength: sound.hit });
        }
        let life = if stage.is_calm { 2.4 } else { 1.4 };
        self.rings.retain_mut(|ring| {
            ring.age += stage.passed / life;
            ring.age < 1.
        });
    }

    fn paint(&self, sound: &Sound, stage: &Stage, tones: &Tones, pen: &mut Pen) {
        let (height, center) = (stage.height, [stage.width / 2., stage.height / 2.]);
        let count = SLICES[stage.variant as usize % SLICES.len()];
        let start = height * 0.45;
        for ring in &self.rings {
            let radius = start + ring.age * (stage.width / 2. - start).max(0.);
            let spread = 0.775 * (height * 0.5) / radius.max(height * 0.5);
            let ink = tones.at(ring.age).clear((1. - ring.age) * ring.strength * 0.9);
            for side in [0., PI] {
                let points: Vec<_> = arc(center, radius, side - spread, side + spread).collect();
                pen.line(&points, 2.2 * (1. - ring.age) + 0.6, ink, ink);
            }
        }
        for slice in 0..count {
            let part = slice as f32 / count as f32;
            let level = sound.band((slice as f32 + 0.3) / count as f32 * 0.92);
            let middle = self.turn + part * TAU;
            let half = TAU / count as f32 * 0.5 - 0.075;
            let (inside, outside) = (height * 0.17, height * 0.27 + level * height * 0.21);
            let outer = arc(center, outside, middle - half, middle + half);
            let inner = arc(center, inside, middle + half * 0.85, middle - half * 0.85);
            let points: Vec<_> = outer.chain(inner).collect();
            pen.shape(&points, tones.at(slice as f32 / (count - 1) as f32).clear(0.5 + 0.5 * level));
        }
        pen.dot(center[0], center[1], height * 0.075 + sound.beat * 1.7, tones.0[0]);
    }
}
