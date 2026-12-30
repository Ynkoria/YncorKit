use super::flow::{Flow, Layout, ease};
use crate::taskbar::visuals::kit::unit;
use crate::taskbar::visuals::random::Random;
use crate::taskbar::visuals::shape::Shape;
use crate::taskbar::visuals::{Paint, Pen, Stage, Tones, Visual, WHITE};
use yncorkit_audio::Sound;

const CROWD: u32 = 1;
const LARGE: u32 = 2;
const APART: [f32; 3] = [37., 25., 62.];
const SIZES: [f32; 3] = [7.5, 5.6, 10.5];

#[derive(Default)]
pub struct Jellyfish {
    flow: Flow,
    layout: Layout,
    swimmers: Vec<Swimmer>,
    dust: Vec<[f32; 4]>,
}

struct Swimmer {
    x: f32,
    size: f32,
    lift: f32,
    speed: f32,
    beat: f32,
    squeeze: f32,
    part: f32,
    tone: f32,
    level: f32,
}

impl Jellyfish {
    fn lay_out(&mut self, stage: &Stage) {
        let (width, mut random) = (stage.width, Random::new(103));
        let variant = stage.variant as usize % 3;
        let count = stage.count(APART[variant], 2).min(56);
        let swimmer = |place: usize| Swimmer {
            x: (place as f32 + 0.5 + (random.next() - 0.5) * 0.35) * width / count as f32,
            size: SIZES[variant] * (0.8 + 0.42 * random.next()),
            lift: 0.,
            speed: 0.,
            beat: random.next() * 6.,
            squeeze: 0.,
            part: (place as f32 + 0.5) / count as f32,
            tone: random.next(),
            level: 0.,
        };
        self.swimmers = (0..count).map(swimmer).collect();
        let speck = |_| {
            let (x, y) = (random.next() * width, random.next() * stage.height);
            [x, y, 0.6 + random.next() * 0.5, random.next()]
        };
        self.dust = (0..stage.count(11., 1)).map(speck).collect();
    }

    fn swimmer(&self, one: &Swimmer, stage: &Stage, tones: &Tones, pen: &mut Pen) {
        let level = one.level;
        let squeeze = one.squeeze * (0.4 + 0.6 * (level * 2.).min(1.));
        let wide = one.size * (1. - 0.2 * squeeze + 0.12 * level);
        let tall = one.size * (0.92 + 0.3 * squeeze);
        let x = one.x + (self.flow.time * 0.7 + one.tone * 9.).sin() * 3.;
        let (middle, spread) = if stage.variant == LARGE { (0.4, 3.) } else { (0.41, 9.) };
        let y = stage.height * middle + (one.tone - 0.5) * spread + one.lift;
        let (ink, seen, long) = (tones.at(one.tone * 0.95), 0.6 + 0.4 * level, one.size * (2. + 0.5 * squeeze));
        pen.dot(x, y - tall * 0.3, wide * 1.6, ink.clear(0.06 + 0.14 * level));
        let arms = if stage.variant == CROWD { 3 } else { 5 };
        let mut shape = Shape::default();
        for arm in 0..arms {
            let side = arm as f32 / (arms - 1) as f32 * 2. - 1.;
            let points: [[f32; 2]; 6] = std::array::from_fn(|step| {
                let part = step as f32 / 5.;
                let wave = (part * 5. - one.beat * 1.3 + arm as f32 * 0.9).sin() * part * 2.6;
                let pull = side * part * wide * 0.18 * (1. + squeeze * 2.);
                [x + side * wide * 0.78 + wave - pull, y + part * long * (1. - 0.18 * side.abs())]
            });
            shape.go(points[0][0], points[0][1]).smooth(&points);
        }
        pen.trace(&shape, 1.2, Paint::down(y, y + long, ink.light(0.2).clear(seen * 0.9), ink.clear(0.05)));
        if stage.variant != CROWD {
            for side in [-1., 1.] {
                let edge = |step: usize, way: f32| {
                    let part = step as f32 / 4.;
                    let half = (1. - part) * wide * 0.17 + 0.5;
                    let wave = (part * 4.4 - one.beat * 1.3 + side).sin() * part * 2.8;
                    [x + side * wide * 0.2 + wave + way * half, y - 1. + part * long * 0.72]
                };
                let left: [[f32; 2]; 5] = std::array::from_fn(|step| edge(step, -1.));
                let right: [[f32; 2]; 5] = std::array::from_fn(|step| edge(4 - step, 1.));
                let ink = ink.light(0.4).clear(seen * 0.42);
                pen.ribbon(&left, &right, ink, ink);
            }
        }
        let mut bell = Shape::default();
        bell.go(x - wide, y)
            .curve([x - wide * 1.06, y - tall * 0.72], [x - wide * 0.55, y - tall], [x, y - tall])
            .curve([x + wide * 0.55, y - tall], [x + wide * 1.06, y - tall * 0.72], [x + wide, y]);
        for fold in 0..4 {
            let fold = fold as f32;
            let over = [x + wide - (fold + 0.5) * wide / 2., y + wide * 0.24];
            bell.bend(over, [x + wide - (fold + 1.) * wide / 2., y]);
        }
        bell.close();
        pen.fill(&bell, Paint::down(y - tall, y + 2., ink.light(0.5).clear(seen), ink.clear(seen * 0.5)));
        let core = ink.light(0.75).clear(0.25 + 0.55 * level);
        pen.oval([x, y - tall * 0.42], [wide * 0.4, tall * 0.2], 0., core);
        let shine = WHITE.clear(0.35 + 0.45 * level);
        pen.oval([x - wide * 0.42, y - tall * 0.66], [wide * 0.17, wide * 0.09], -0.7, shine);
    }
}

impl Visual for Jellyfish {
    fn step(&mut self, sound: &Sound, stage: &Stage) {
        if self.layout.changed(stage) {
            self.lay_out(stage);
        }
        let passed = self.flow.step(sound, stage, 0.8);
        for one in &mut self.swimmers {
            one.level = ease(one.level, sound.band(one.part), stage, [0.07, 0.4]);
            one.beat += passed * (2. + 4.5 * one.level);
            one.squeeze = one.beat.sin().max(0.).powi(3);
            one.speed += passed * (-(4. + 40. * one.level) * one.squeeze + 3.4 + one.lift * 1.1);
            one.speed *= (-passed * 1.5).exp();
            one.lift = (one.lift + one.speed * passed).clamp(-5., 7.);
        }
        for speck in &mut self.dust {
            speck[1] -= passed * (1.5 + 3. * speck[3]);
            if speck[1] < 0. {
                speck[1] += stage.height;
            }
        }
    }

    fn paint(&self, sound: &Sound, stage: &Stage, tones: &Tones, pen: &mut Pen) {
        for [x, y, radius, glow] in &self.dust {
            pen.dot(*x, *y, *radius, tones.0[0].clear(0.14 + 0.5 * glow * unit(sound.treble * 1.4)));
        }
        for one in &self.swimmers {
            self.swimmer(one, stage, tones, pen);
        }
    }
}
