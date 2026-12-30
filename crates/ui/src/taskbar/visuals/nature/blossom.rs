use super::flow::{Flow, Layout, NIGHT, ease};
use crate::taskbar::visuals::kit::{mix, unit};
use crate::taskbar::visuals::random::Random;
use crate::taskbar::visuals::shape::Shape;
use crate::taskbar::visuals::{Pen, Stage, Tones, Visual};
use std::f32::consts::{FRAC_PI_2, TAU};
use yncorkit_audio::Sound;

const SHOWER: u32 = 1;
const AUTUMN: u32 = 2;
const BARK: u32 = 0x3a2a2a;
const MOST_FALLING: usize = 110;

#[derive(Default)]
pub struct Blossom {
    flow: Flow,
    layout: Layout,
    random: Random,
    flowers: Vec<Flower>,
    twigs: Vec<[f32; 4]>,
    falling: Vec<Petal>,
    due: f32,
}

struct Flower {
    x: f32,
    y: f32,
    part: f32,
    size: f32,
    turn: f32,
    tone: f32,
    level: f32,
}

struct Petal {
    x: f32,
    y: f32,
    angle: f32,
    turn: f32,
    speed: f32,
    tone: f32,
}

struct Leaf {
    at: [f32; 2],
    size: f32,
    angle: f32,
    tone: f32,
    seen: f32,
}

impl Blossom {
    fn lay_out(&mut self, stage: &Stage) {
        let (width, random) = (stage.width, &mut self.random);
        self.flowers.clear();
        self.twigs.clear();
        self.falling.clear();
        let apart = (width / 80.).max(10.5);
        let (mut x, mut side) = (apart * 0.5, 1.);
        while x < width - 2. {
            side = -side;
            let y = bough(x);
            let far = 5. + random.next() * 9.;
            let (end_x, end_y) = (x + 4. + random.next() * 5., (y + side * far).clamp(7., stage.height - 8.));
            self.twigs.push([x, y, end_x, end_y]);
            let mut add = |x: f32, y: f32, size: f32, random: &mut Random| {
                let (turn, tone) = (random.next() * 9., random.next());
                self.flowers.push(Flower { x, y, part: unit(x / width), size, turn, tone, level: 0. });
            };
            let size = 5.6 + random.next() * 2.4;
            add(end_x, end_y, size, random);
            if random.next() < 0.3 {
                let size = 4.6 + random.next() * 1.4;
                add(x + 1., y - 1., size, random);
            }
            x += apart * (0.8 + random.next() * 0.4);
        }
    }

    fn drop(&mut self, count: usize) {
        if self.flowers.is_empty() {
            return;
        }
        for _ in 0..count {
            let random = &mut self.random;
            let place = (random.next() * self.flowers.len() as f32) as usize % self.flowers.len();
            let flower = &self.flowers[place];
            self.falling.push(Petal {
                x: flower.x,
                y: flower.y,
                angle: random.next() * 6.,
                turn: random.next() * 9.,
                speed: 9. + random.next() * 8.,
                tone: flower.tone,
            });
        }
    }

    fn flower(&self, flower: &Flower, y: f32, tones: &Tones, pen: &mut Pen) {
        let ([light, warm, deep], level) = (tones.0, flower.level);
        if level < 0.12 {
            let ink = warm.mix(light, flower.tone * 0.5);
            return pen.oval([flower.x, y], [2., 2.7], flower.turn.sin() * 0.5, ink);
        }
        let angle = flower.turn + (self.flow.time + flower.turn).sin() * 0.12;
        let size = flower.size * (0.42 + 0.68 * level);
        let petals = |long: f32, wide: f32| {
            let mut shape = Shape::default();
            for petal in 0..5 {
                shape.leaf([flower.x, y], long, angle + petal as f32 * TAU / 5., wide);
            }
            shape
        };
        let ink = warm.mix(light, flower.tone * 0.8).light(0.42);
        pen.fill(&petals(size, 0.5 + 0.16 * level), ink);
        pen.fill(&petals(size * 0.52, 0.2), warm.mix(deep, 0.35).clear(0.85));
        pen.dot(flower.x, y, 1.15 + 0.4 * level, light.light(0.55));
    }
}

impl Visual for Blossom {
    fn step(&mut self, sound: &Sound, stage: &Stage) {
        if self.layout.changed(stage) {
            self.lay_out(stage);
        }
        let passed = self.flow.step(sound, stage, 1. + sound.middle);
        for flower in &mut self.flowers {
            flower.level = ease(flower.level, unit(sound.band(flower.part) * 1.25), stage, [0.09, 0.55]);
        }
        let is_shower = stage.variant == SHOWER;
        if sound.hit > 0. {
            self.drop(if is_shower { 4 } else { 2 } * (stage.width / 500.).ceil() as usize);
        }
        self.due += if is_shower { passed * sound.power * stage.width * 0.035 } else { 0. };
        while self.due > 1. {
            self.due -= 1.;
            self.drop(1);
        }
        let time = self.flow.time;
        for petal in &mut self.falling {
            petal.y += petal.speed * passed * (1. + 0.5 * (time * 2. + petal.turn).sin());
            petal.x += passed * (9. + 14. * sound.bass + 12. * (time * 1.7 + petal.turn).sin());
            petal.angle += passed * (1.4 + petal.turn.sin());
        }
        self.falling.retain(|petal| petal.y < stage.height + 5.);
        let extra = self.falling.len().saturating_sub(MOST_FALLING);
        self.falling.drain(..extra);
    }

    fn paint(&self, sound: &Sound, stage: &Stage, tones: &Tones, pen: &mut Pen) {
        let ([light, warm, deep], time) = (tones.0, self.flow.time);
        let bark = deep.toward(BARK, 0.62);
        let sway = |x: f32| (time * 1.3 + x * 0.02).sin() * (0.5 + 1.6 * sound.bass);
        let mut shape = Shape::default();
        for [x, y, end_x, end_y] in &self.twigs {
            let base = y + sway(*x);
            shape.go(x - 3., base).bend([x + 2., base], [*end_x, end_y + sway(*end_x)]);
        }
        pen.trace_round(&shape, 1.5, bark);
        let count = ((stage.width / 10.) as usize).max(12);
        let edge = |place: usize, side: f32| {
            let part = place as f32 / count as f32;
            let x = part * (stage.width + 8.) - 4.;
            [x, bough(x) + sway(x) + side * mix(2.7, 1.1, part)]
        };
        let upper: Vec<_> = (0..=count).map(|place| edge(place, -1.)).collect();
        let lower: Vec<_> = (0..=count).rev().map(|place| edge(place, 1.)).collect();
        pen.ribbon(&upper, &lower, bark, bark);
        let is_autumn = stage.variant == AUTUMN;
        for flower in &self.flowers {
            let (y, level) = (flower.y + sway(flower.x), flower.level);
            if is_autumn {
                let swing = (time * 1.8 + flower.turn).sin() * (0.1 + 0.4 * level);
                let angle = FRAC_PI_2 + flower.turn.sin() * 0.9 + swing;
                let size = 4.5 + flower.size * 1.05 * level;
                leaf(pen, &Leaf { at: [flower.x, y], size, angle, tone: flower.tone, seen: 1. }, tones);
            } else {
                self.flower(flower, y, tones, pen);
            }
        }
        for Petal { x, y, angle, turn, tone, .. } in &self.falling {
            if is_autumn {
                leaf(pen, &Leaf { at: [*x, *y], size: 7., angle: *angle, tone: *tone, seen: 0.95 }, tones);
            } else {
                let tall = 0.8 + (time * 2.3 + turn).sin().abs();
                let ink = warm.mix(light, tone * 0.8).light(0.35).clear(0.95);
                pen.oval([*x, *y], [2.7, tall], *angle, ink);
            }
        }
    }
}

fn bough(x: f32) -> f32 {
    22. + 6.5 * (x * 0.0175 + 0.6).sin() + 2.6 * (x * 0.051 + 2.).sin()
}

fn leaf(pen: &mut Pen, leaf: &Leaf, tones: &Tones) {
    let ([x, y], ink) = (leaf.at, tones.at(leaf.tone));
    let mut shape = Shape::default();
    shape.leaf([x, y], leaf.size, leaf.angle, 0.62);
    pen.fill(&shape, ink.clear(leaf.seen));
    let (sin, cos) = leaf.angle.sin_cos();
    let at = |part: f32| [x + cos * leaf.size * part, y + sin * leaf.size * part];
    let vein = ink.toward(NIGHT, 0.45).clear(leaf.seen);
    pen.line(&[at(-0.22), at(0.72)], 1., vein, vein);
}
