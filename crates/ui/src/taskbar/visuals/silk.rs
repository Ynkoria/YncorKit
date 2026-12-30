use super::{Pen, Stage, Tones, Visual};
use std::f32::consts::{PI, TAU};
use yncorkit_audio::Sound;

const STRIPS: [usize; 3] = [3, 2, 5];
const WAVE: f32 = 300.;

pub struct Silk {
    flow: f32,
}

impl Default for Silk {
    fn default() -> Self {
        Self { flow: 3. }
    }
}

impl Visual for Silk {
    fn step(&mut self, sound: &Sound, stage: &Stage) {
        let pace = if stage.is_calm { 0.45 } else { 0.9 };
        self.flow += stage.passed * pace * (0.35 + sound.power * 1.5);
    }

    fn paint(&self, sound: &Sound, stage: &Stage, tones: &Tones, pen: &mut Pen) {
        let (width, height, flow) = (stage.width, stage.height, self.flow);
        let count = STRIPS[stage.variant as usize % STRIPS.len()];
        let steps = ((width / 11.) as usize).clamp(10, 120);
        for strip in 0..count {
            let (part, turn) = (strip as f32 / (count - 1) as f32, strip as f32);
            let levels = [0.04, 0.12, 0.2].map(|start| sound.band(start + part * 0.6));
            let energy = 0.14 + 1.15 * levels.iter().sum::<f32>() / 3.;
            let (mut upper, mut lower) = (Vec::with_capacity(steps + 1), Vec::with_capacity(steps + 1));
            for step in 0..=steps {
                let place = step as f32 / steps as f32;
                let shape = (PI * place).sin().max(0.).powf(0.6);
                let angle = place * width / WAVE * TAU;
                let wave = (angle * (1.1 + turn * 0.35) + flow * (1.3 + turn * 0.4) + turn * 2.).sin()
                    + 0.45 * (angle * 2.3 - flow * 1.7 + turn).sin();
                let middle = height / 2. + shape * energy * height * 0.3 * wave;
                let body = 0.65 + 0.35 * (angle * 1.4 + flow + turn * 1.3).sin();
                let half = (1.2 + energy * height * 0.2) * shape * body;
                let inside = |y: f32| y.clamp(1., height - 1.);
                upper.push([place * width, inside(middle - half)]);
                lower.push([place * width, inside(middle + half)]);
            }
            lower.reverse();
            let ink = tones.at(part);
            pen.ribbon(&upper, &lower, ink.clear(0.62), tones.at(part + 0.35).clear(0.5));
            let light = ink.toward(0xffffff, 0.35).clear(0.9);
            pen.curve(&upper, 1.1, light, light);
        }
    }
}
