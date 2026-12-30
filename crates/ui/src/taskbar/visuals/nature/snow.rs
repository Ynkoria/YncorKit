use super::flow::{Flow, Layout, NIGHT, ease};
use crate::taskbar::visuals::kit::{mix, unit};
use crate::taskbar::visuals::random::Random;
use crate::taskbar::visuals::shape::Shape;
use crate::taskbar::visuals::{Ink, Paint, Pen, Stage, Tones, Visual};
use yncorkit_audio::Sound;

const LIT: u32 = 1;
const BLIZZARD: u32 = 2;
const MOST_CRUMBS: usize = 120;

#[derive(Default)]
pub struct Snow {
    flow: Flow,
    layout: Layout,
    random: Random,
    firs: Vec<Fir>,
    flakes: Vec<[f32; 4]>,
    crumbs: Vec<Crumb>,
}

struct Fir {
    x: f32,
    tall: f32,
    wide: f32,
    snow: f32,
    turn: f32,
    level: f32,
}

struct Crumb {
    at: [f32; 2],
    speed: [f32; 2],
    age: f32,
}

impl Snow {
    fn lay_out(&mut self, stage: &Stage) {
        let (width, random) = (stage.width, &mut self.random);
        let apart = (width / 60.).max(20.);
        self.firs.clear();
        self.crumbs.clear();
        let mut x = apart * 0.45;
        while x < width {
            self.firs.push(Fir {
                x,
                tall: 23. + random.next() * 16.,
                wide: 15. + random.next() * 6.,
                snow: 1.,
                turn: random.next() * 9.,
                level: 0.,
            });
            x += apart * (0.75 + random.next() * 0.5);
        }
        let count = width * if stage.variant == BLIZZARD { 0.32 } else { 0.11 };
        let flake = |_| {
            let (x, y) = (random.next() * width, random.next() * stage.height);
            [x, y, 0.7 + random.next() * 0.7, random.next() * 9.]
        };
        self.flakes = (0..count.min(220.) as usize).map(flake).collect();
    }

    fn shake(&mut self, stage: &Stage) {
        for _ in 0..(self.firs.len() as f32 * 0.24).ceil() as usize {
            let random = &mut self.random;
            let place = (random.next() * self.firs.len() as f32) as usize % self.firs.len();
            let fir = &mut self.firs[place];
            if fir.snow < 0.6 {
                continue;
            }
            fir.snow = 0.18;
            for _ in 0..7 {
                let x = fir.x + (random.next() - 0.5) * fir.wide * 0.9;
                let y = stage.height - 4. - fir.tall * (0.2 + 0.6 * random.next());
                let speed = [(random.next() - 0.5) * 16., 4. + random.next() * 10.];
                self.crumbs.push(Crumb { at: [x, y], speed, age: 0. });
            }
        }
    }

    fn fir(&self, fir: &Fir, sound: &Sound, stage: &Stage, tones: &Tones, pen: &mut Pen) {
        let (x, level, floor) = (fir.x, fir.level, stage.height - 3.);
        let [light, warm, deep] = tones.0;
        let (white, green) = (light.light(0.72), deep.toward(NIGHT, 0.42));
        let tall = fir.tall * (0.84 + 0.24 * level);
        let lean = (self.flow.time * 2.2 + fir.turn).sin() * (1. + 5. * level);
        pen.rect([x - 1.3, floor - 3., 2.6, 4.], 0., green.toward(NIGHT, 0.5));
        let spot = |part: f32| [x + lean * (1. - part).powf(1.4), floor - 2. - tall * (1. - part)];
        for (row, [from, to, wide]) in [[0., 0.44, 0.52], [0.27, 0.74, 0.78], [0.55, 1., 1.]].into_iter().enumerate() {
            let ([top_x, top], [low_x, low]) = (spot(from), spot(to));
            let half = fir.wide * wide / 2.;
            let bow = |foot: f32| mix(top, foot, 0.6);
            let mut shape = Shape::default();
            shape
                .go(top_x, top)
                .bend([low_x + half * 0.35, bow(low)], [low_x + half, low])
                .bend([low_x, low + 2.2], [low_x - half, low])
                .bend([low_x - half * 0.35, bow(low)], [top_x, top])
                .close();
            pen.fill(&shape, Paint::down(top, low, green.mix(warm, 0.22 + 0.3 * level), green));
            let part = 0.34 + 0.42 * fir.snow;
            let (edge, middle, side) = (mix(top, low, part), mix(top_x, low_x, part), half * part * 0.82);
            let mut shape = Shape::default();
            shape
                .go(top_x, top - 0.8)
                .bend([middle + side * 0.4, bow(edge)], [middle + side, edge])
                .bend([middle + side * 0.6, edge - 2.4], [middle + side * 0.2, edge - 0.3])
                .bend([middle - side * 0.25, edge - 2.8], [middle - side * 0.45, edge])
                .bend([middle - side * 0.75, edge - 1.8], [middle - side, edge - 0.2])
                .bend([middle - side * 0.4, bow(edge)], [top_x, top - 0.8])
                .close();
            pen.fill(&shape, white.clear(0.93));
            if stage.variant == LIT {
                self.lights(row, [low_x, low, half], fir, sound, stage, tones, pen);
            }
        }
        if stage.variant == LIT {
            let ink = light.light(0.3).clear(0.5 + 0.5 * level);
            pen.sparkle([x + lean, floor - 3. - tall], 3. + 2.4 * level, ink);
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn lights(&self, row: usize, [x, y, half]: [f32; 3], fir: &Fir, sound: &Sound, stage: &Stage, tones: &Tones, pen: &mut Pen) {
        for place in 0..3 {
            if row == 0 && place != 1 {
                continue;
            }
            let part = fir.x / stage.width * 0.7 + (row * 3 + place) as f32 * 0.035;
            let glow = unit(sound.band(unit(part)) * 1.5 - 0.1);
            let ink = tones.at(((row + place + 2) % 3) as f32 * 0.4);
            let (x, y) = (x + (place as f32 - 1.) * half * 0.66, if place == 1 { y + 0.9 } else { y });
            pen.dot(x, y, 4., ink.clear(0.25 * glow));
            pen.dot(x, y, 1.5, ink.light(0.35 * glow).clear(0.35 + 0.65 * glow));
        }
    }
}

impl Visual for Snow {
    fn step(&mut self, sound: &Sound, stage: &Stage) {
        if self.layout.changed(stage) {
            self.lay_out(stage);
        }
        let passed = self.flow.step(sound, stage, 1. + sound.power);
        for fir in &mut self.firs {
            fir.level = ease(fir.level, sound.band(unit(fir.x / stage.width)), stage, [0.05, 0.28]);
            fir.snow = (fir.snow + passed * 0.45).min(1.);
        }
        if sound.hit > 0. && !self.firs.is_empty() {
            self.shake(stage);
        }
        let rest = self.flow.rest(stage);
        for crumb in &mut self.crumbs {
            crumb.speed[1] += 60. * passed;
            crumb.at[0] += crumb.speed[0] * passed;
            crumb.at[1] += crumb.speed[1] * passed;
            crumb.age += passed * 1.1 + rest;
        }
        self.crumbs.retain(|crumb| crumb.age < 1. && crumb.at[1] < stage.height - 3.);
        let extra = self.crumbs.len().saturating_sub(MOST_CRUMBS);
        self.crumbs.drain(..extra);
        let is_wild = stage.variant == BLIZZARD;
        let wind = if is_wild { -46. - sound.bass * 70. } else { -3. - sound.bass * 8. };
        for [x, y, size, turn] in &mut self.flakes {
            *y += passed * (9. + *size * 8. + if is_wild { 12. } else { 0. });
            *x += passed * (wind + (self.flow.time + *turn).sin() * 5.);
            if *y > stage.height - 3. {
                *y = -2.;
                *x = self.random.next() * (stage.width + if is_wild { 60. } else { 0. });
            }
            if *x < -3. {
                *x += stage.width + 5.;
            }
        }
    }

    fn paint(&self, sound: &Sound, stage: &Stage, tones: &Tones, pen: &mut Pen) {
        let (width, height) = (stage.width, stage.height);
        let white: Ink = tones.0[0].light(0.72);
        for fir in &self.firs {
            self.fir(fir, sound, stage, tones, pen);
        }
        let mut ground = Shape::default();
        ground.go(0., height);
        let count = ((width / 26.) as usize).max(6);
        for place in 0..=count {
            let x = place as f32 / count as f32 * width;
            ground.line(x, height - 3.4 - 1.5 * (place as f32 * 1.9).sin());
        }
        ground.line(width, height).close();
        pen.fill(&ground, Paint::down(height - 6., height, white, tones.0[2].light(0.25)));
        if stage.variant == BLIZZARD {
            let mut shape = Shape::default();
            for [x, y, size, _] in &self.flakes {
                shape.oval([*x, *y], [size * 2.1, size * 0.75], -0.25);
            }
            pen.fill(&shape, white.clear(0.85));
        } else {
            for [x, y, size, _] in &self.flakes {
                pen.dot(*x, *y, *size, white.clear(0.85));
            }
        }
        for crumb in &self.crumbs {
            pen.dot(crumb.at[0], crumb.at[1], 1.5 * (1. - crumb.age * 0.6), white);
        }
    }
}
