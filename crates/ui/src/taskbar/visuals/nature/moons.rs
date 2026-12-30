use super::flow::{Flow, Layout, NIGHT, ease};
use crate::taskbar::visuals::kit::{mix, unit};
use crate::taskbar::visuals::random::Random;
use crate::taskbar::visuals::shape::Shape;
use crate::taskbar::visuals::{Paint, Pen, Stage, Tones, Visual};
use std::f32::consts::{FRAC_PI_2, PI};
use yncorkit_audio::Sound;

const MIDDLE_LARGE: u32 = 1;
const CRESCENTS: u32 = 2;
const CRATERS: [[f32; 3]; 5] =
    [[0.42, -0.34, 0.17], [0.6, 0.22, 0.13], [0.12, 0.42, 0.2], [-0.3, -0.1, 0.22], [-0.5, 0.42, 0.12]];

#[derive(Default)]
pub struct Moons {
    flow: Flow,
    layout: Layout,
    stars: Vec<[f32; 4]>,
    moons: Vec<Moon>,
}

struct Moon {
    x: f32,
    size: f32,
    part: f32,
    turn: f32,
    level: f32,
}

impl Moons {
    fn lay_out(&mut self, stage: &Stage) {
        let (width, mut random) = (stage.width, Random::new(113));
        let star = |_| {
            let (x, y) = (random.next() * width, random.next() * stage.height);
            [x, y, 0.6 + random.next() * 0.5, random.next()]
        };
        self.stars = (0..stage.count(13., 1)).map(star).collect();
        let count = match stage.variant {
            MIDDLE_LARGE => stage.count(40., 3) | 1,
            CRESCENTS => stage.count(46., 3),
            _ => stage.count(37.5, 3),
        };
        let half = (count - 1) as f32 / 2.;
        let moon = |place: usize| {
            let far = (place as f32 - half).abs() / half;
            let small = (far * (count as f32 / 9.).max(1.)).min(1.).powf(0.7);
            let size = if stage.variant == MIDDLE_LARGE { mix(16.5, 8.5, small) } else { 14. };
            let part = place as f32 / (count - 1) as f32;
            Moon { x: 0., size, part, turn: random.next() * 6., level: 0. }
        };
        self.moons = (0..count).map(moon).collect();
        let taken: f32 = self.moons.iter().map(|moon| moon.size * 2.).sum();
        let (gap, mut x) = ((width - taken) / count as f32, 0.);
        for moon in &mut self.moons {
            moon.x = x + gap / 2. + moon.size;
            x += moon.size * 2. + gap;
        }
    }

    fn moon(&self, moon: &Moon, stage: &Stage, tones: &Tones, pen: &mut Pen) {
        let ([light, warm, deep], level) = (tones.0, moon.level);
        let is_crescent = stage.variant == CRESCENTS;
        let (x, size) = (moon.x, moon.size * (1. + 0.05 * level));
        let y = stage.height / 2. + (self.flow.time * 0.8 + moon.part * 7.).sin() * 1.2;
        let ink = if is_crescent { light.mix(warm, moon.part * 0.6) } else { tones.at(moon.part * 0.9) };
        let bright = ink.light(0.3 + 0.3 * level);
        pen.dot(x, y, (size * 1.42).min(23.), ink.clear(0.04 + 0.15 * level * level));
        pen.dot(x, y, size, deep.toward(NIGHT, 0.72));
        let full = if is_crescent { 0.1 + 0.52 * level } else { 0.07 + 0.93 * level };
        let (bend, side) = (1. - 2. * full, if is_crescent { -1. } else { 1. });
        let turn = if is_crescent { -0.45 } else { 0. };
        pen.moved([x, y], turn, [1., 1.], |pen| {
            let outer = if side > 0. { FRAC_PI_2 } else { -FRAC_PI_2 - PI };
            let inner = if (bend > 0.) == (side > 0.) { -FRAC_PI_2 } else { FRAC_PI_2 + PI };
            let mut shape = Shape::default();
            shape
                .arc([0., 0.], [size, size], 0., [-FRAC_PI_2, outer])
                .arc([0., 0.], [bend.abs() * size, size], 0., [FRAC_PI_2, inner])
                .close();
            let paint = Paint::across(-size * side, size * side, bright.mix(ink, 0.35), bright);
            pen.fill(&shape, paint);
            for [across, down, radius] in CRATERS {
                let edge = bend * (1. - down * down).sqrt();
                if across - radius > edge {
                    let crater = ink.mix(deep, 0.45).clear(0.5);
                    pen.dot(across * side * size, down * size, radius * size, crater);
                }
            }
        });
        if is_crescent && level > 0.25 {
            let at = [x + size + 8.5, y - 8. + moon.turn.fract() * 14.];
            pen.sparkle(at, 1.5 + 5.5 * level, light.light(0.6).clear(unit(level * 1.4 - 0.3)));
        }
    }
}

impl Visual for Moons {
    fn step(&mut self, sound: &Sound, stage: &Stage) {
        if self.layout.changed(stage) {
            self.lay_out(stage);
        }
        self.flow.step(sound, stage, 1.);
        let from_middle = stage.variant == MIDDLE_LARGE;
        for moon in &mut self.moons {
            let part = if from_middle { (moon.part - 0.5).abs() * 1.8 } else { moon.part };
            moon.level = ease(moon.level, unit(sound.band(part) * 1.22), stage, [0.09, 0.5]);
        }
    }

    fn paint(&self, sound: &Sound, stage: &Stage, tones: &Tones, pen: &mut Pen) {
        for [x, y, radius, glow] in &self.stars {
            let seen = 0.12 + 0.55 * glow * unit(sound.treble * 1.5);
            pen.dot(*x, *y, *radius, tones.0[0].light(0.5).clear(seen));
        }
        for moon in &self.moons {
            self.moon(moon, stage, tones, pen);
        }
    }
}
