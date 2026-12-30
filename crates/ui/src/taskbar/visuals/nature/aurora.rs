use super::flow::{Flow, Layout, between, ease_all};
use crate::taskbar::visuals::kit::unit;
use crate::taskbar::visuals::random::Random;
use crate::taskbar::visuals::shape::Shape;
use crate::taskbar::visuals::{Ink, Pen, Stage, Tones, Visual};
use yncorkit_audio::Sound;

const SINGLE: u32 = 1;
const STARRY: u32 = 2;
const DARK: u32 = 0x0f0e13;

#[derive(Default)]
pub struct Aurora {
    flow: Flow,
    layout: Layout,
    levels: Vec<f32>,
    pines: Vec<[f32; 3]>,
    stars: Vec<[f32; 4]>,
}

impl Aurora {
    fn curtain(&self, row: f32, stage: &Stage, tones: &Tones, pen: &mut Pen) {
        let (width, height, time) = (stage.width, stage.height, self.flow.time);
        let is_back = row > 0.;
        let step = (width / 230.).max(3.);
        let bent = |x: f32| {
            x + 11. * (x * (0.034 + 0.011 * row) + time * 0.8 + row * 2.4).sin()
                + 4.5 * (x * 0.093 - time * 1.2 + row).sin()
        };
        for place in -5..(width / step) as i32 + 5 {
            let x = place as f32 * step;
            let part = unit(x / width);
            let level = between(&self.levels, if is_back { 1. - part } else { part });
            let (first, last) = (bent(x), bent(x + step));
            let fold = 0.5 + 0.5 * (x * 0.42 + 2.6 * (x * 0.06 + time * 0.5).sin() + time * 1.6).sin();
            let foot = height * if is_back { 0.6 } else { 0.78 }
                + 4.5 * (x * 0.021 + time * 0.6 + row * 3.).sin()
                + 2.5 * (x * 0.056 - time * 0.9).sin();
            let tall = height * (0.14 + 0.7 * level) * (0.72 + 0.28 * fold);
            let seen = (0.16 + 0.95 * level) * (0.42 + 0.58 * fold) * if is_back { 0.62 } else { 1. };
            let turn = (x * 0.012 + time * 0.3).sin();
            let part = if is_back { 0.75 } else { 0.15 + 0.35 * turn * turn };
            let ink = tones.0[0].mix(tones.0[1], part).clear(seen.min(1.));
            let (left, wide) = (first.min(last), (last - first).abs() + 0.7);
            pen.fading([left, foot - tall, wide, tall], 0., tones.0[2].clear(0.), ink);
            pen.fading([left, foot, wide, 4.], 0., ink, ink.clear(0.));
        }
    }
}

impl Visual for Aurora {
    fn step(&mut self, sound: &Sound, stage: &Stage) {
        if self.layout.changed(stage) {
            let mut random = Random::new(31);
            self.pines.clear();
            let mut x = -4.;
            while x < stage.width + 8. {
                let tall = 7. + random.next() * random.next() * 13.;
                self.pines.push([x, 8. + random.next() * 5., tall]);
                x += 5. + random.next() * 9.;
            }
            let star = |_| {
                let x = random.next() * stage.width;
                [x, 2. + random.next() * stage.height * 0.55, 0.5 + random.next() * 0.5, random.next()]
            };
            self.stars = (0..stage.count(9., 1)).map(star).collect();
        }
        self.flow.step(sound, stage, 0.55 + sound.power * 0.9);
        ease_all(&mut self.levels, 24, sound, stage, [0.1, 0.5]);
    }

    fn paint(&self, sound: &Sound, stage: &Stage, tones: &Tones, pen: &mut Pen) {
        if stage.variant == STARRY {
            for [x, y, radius, glow] in &self.stars {
                let seen = 0.25 + 0.6 * unit(sound.treble * 1.4 * glow + 0.1);
                pen.dot(*x, *y, *radius, tones.0[0].light(0.6).clear(seen));
            }
        }
        if stage.variant != SINGLE {
            self.curtain(1., stage, tones, pen);
        }
        self.curtain(0., stage, tones, pen);
        if stage.variant != SINGLE {
            let mut shape = Shape::default();
            for [x, wide, tall] in &self.pines {
                pine(&mut shape, *x, stage.height + 1., *wide, *tall);
            }
            pen.fill(&shape, Ink::from(DARK));
            pen.rect([0., stage.height - 2., stage.width, 2.], 0., Ink::from(DARK));
        }
    }
}

fn pine(shape: &mut Shape, x: f32, y: f32, wide: f32, tall: f32) {
    shape.go(x, y - tall);
    for side in [1., -1.] {
        for step in 1..=3 {
            let step = if side > 0. { step } else { 4 - step };
            let part = step as f32 / 3.;
            let (out, down) = (x + side * wide * part * 0.5, y - tall * (1. - part));
            let notch = [x + side * wide * part * 0.26, down - 0.4];
            if side < 0. && step < 3 {
                shape.line(notch[0], notch[1]);
            }
            shape.line(out, down);
            if side > 0. && step < 3 {
                shape.line(notch[0], notch[1]);
            }
        }
    }
    shape.close();
}
