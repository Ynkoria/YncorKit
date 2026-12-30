use super::flow::{Flow, Layout, ease};
use super::sky::{Figure, SKIES};
use crate::taskbar::visuals::kit::unit;
use crate::taskbar::visuals::random::Random;
use crate::taskbar::visuals::{Pen, Stage, Tones, Visual, WHITE};
use std::f32::consts::PI;
use yncorkit_audio::Sound;

const GAP: f32 = 20.;
const MOST_SIGNS: usize = 60;

#[derive(Default)]
pub struct StarSigns {
    flow: Flow,
    layout: Layout,
    random: Random,
    signs: Vec<Shown>,
    dust: Vec<[f32; 4]>,
    comets: Vec<[f32; 3]>,
    beats: usize,
}

struct Shown {
    figure: Figure,
    x: f32,
    glow: f32,
    age: f32,
    size: f32,
    levels: Vec<f32>,
}

impl StarSigns {
    fn lay_out(&mut self, stage: &Stage) {
        let (width, tall) = (stage.width, stage.height - 13.);
        let sky = SKIES[stage.variant as usize % SKIES.len()];
        self.signs.clear();
        self.comets.clear();
        let mut x = 0.;
        for place in 0..MOST_SIGNS {
            let figure = sky[place % sky.len()].figure();
            let next = x + figure.wide * tall + GAP;
            if place > 0 && next > width {
                break;
            }
            let count = figure.stars.len();
            let (levels, size) = (vec![0.; count], (7.5 / count as f32).min(1.));
            self.signs.push(Shown { figure, x, glow: 0., age: 9., size, levels });
            x = next;
        }
        let spare = (width - x) / self.signs.len() as f32;
        for (place, sign) in self.signs.iter_mut().enumerate() {
            sign.x += GAP / 2. + spare * (place as f32 + 0.5);
        }
        let random = &mut self.random;
        let star = |_| {
            let (x, y) = (random.next() * width, random.next() * stage.height);
            [x, y, 0.55 + random.next() * 0.45, random.next()]
        };
        self.dust = (0..stage.count(8., 1)).map(star).collect();
    }
}

impl Visual for StarSigns {
    fn step(&mut self, sound: &Sound, stage: &Stage) {
        if self.layout.changed(stage) {
            self.lay_out(stage);
        }
        let passed = self.flow.step(sound, stage, 1.);
        let (width, tall, count) = (stage.width, stage.height - 13., self.signs.len());
        if sound.hit > 0. {
            for place in 0..count.div_ceil(5) {
                self.signs[(self.beats * 3 + place * 5) % count].age = 0.;
            }
            if self.beats % 4 == 3 {
                let x = width * (0.1 + 0.6 * self.random.next());
                self.comets.push([x, 2. + self.random.next() * 12., 0.]);
            }
            self.beats += 1;
        }
        for sign in &mut self.signs {
            sign.age += passed * 1.5;
            let middle = (sign.x + sign.figure.wide * tall / 2.) / width;
            let glow = sound.band(unit(middle)) * 0.6 + sound.power * 0.5;
            sign.glow = ease(sign.glow, glow, stage, [0.1, 0.6]);
            for (place, (level, star)) in sign.levels.iter_mut().zip(&sign.figure.stars).enumerate() {
                let part = (sign.x + star[0] * tall) / width * 0.9 + (place % 3) as f32 * 0.04;
                *level = ease(*level, sound.band(unit(part)), stage, [0.05, 0.3]);
            }
        }
        let rest = self.flow.rest(stage);
        for comet in &mut self.comets {
            comet[2] += passed * 1.5 + rest;
        }
        self.comets.retain(|comet| comet[2] < 1.);
    }

    fn paint(&self, sound: &Sound, stage: &Stage, tones: &Tones, pen: &mut Pen) {
        let (tall, [light, warm, _]) = (stage.height - 13., tones.0);
        for [x, y, radius, glow] in &self.dust {
            let seen = 0.16 + 0.5 * glow * unit(sound.treble * 1.6);
            pen.dot(*x, *y, *radius, warm.light(0.5).clear(seen));
        }
        for sign in &self.signs {
            let spot = |star: usize| {
                let [x, y] = sign.figure.stars[star];
                [sign.x + x * tall, 6.5 + y * tall]
            };
            let count = sign.figure.links.len() as f32;
            for (place, [from, to]) in sign.figure.links.iter().enumerate() {
                let near = unit(1. - (sign.age * (count + 2.) - place as f32 - 1.).abs() / 2.);
                let ink = warm.mix(light, near).clear(0.2 + 0.32 * sign.glow + 0.48 * near);
                pen.line(&[spot(*from), spot(*to)], 1.2 + near * 0.9, ink, ink);
            }
            for (place, level) in sign.levels.iter().enumerate() {
                let [x, y] = spot(place);
                let halo = tones.at((place % 3) as f32 * 0.25).clear(0.1 + 0.22 * level);
                pen.dot(x, y, (2.6 + 5. * level) * sign.size, halo);
                let ink = light.light(0.45 + 0.4 * level).clear(0.7 + 0.3 * level);
                pen.dot(x, y, 1.25 + 0.75 * level, ink);
                if *level > 0.2 {
                    pen.sparkle([x, y], (2. + 7. * level) * sign.size, ink);
                }
            }
        }
        for [x, y, age] in &self.comets {
            let (x, y, seen) = (x + age * 90., y + age * 24., (PI * age).sin());
            let tail = [[x - 32., y - 8.5], [x, y]];
            pen.line(&tail, 1.8, light.clear(0.), light.light(0.6).clear(seen));
            pen.dot(x, y, 1.6, WHITE.clear(seen));
        }
    }
}
