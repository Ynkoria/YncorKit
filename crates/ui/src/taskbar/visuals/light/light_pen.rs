use crate::taskbar::visuals::kit::{near, unit};
use crate::taskbar::visuals::random::Random;
use crate::taskbar::visuals::shape::Shape;
use crate::taskbar::visuals::{Ink, Pen, Stage, Tones, Visual, WHITE};
use std::collections::VecDeque;
use std::f32::consts::{FRAC_PI_4, TAU};
use yncorkit_audio::Sound;

const MOMENT: f32 = 0.006;
const PIECES: usize = 18;
const SKIPPED: usize = 3;
const MOST_SPARKS: usize = 40;
const DOUBLE: u32 = 1;
const STARRY: u32 = 2;

pub struct LightPen {
    way: VecDeque<Trace>,
    sparks: Vec<Spark>,
    random: Random,
    x: Option<f32>,
    turn: f32,
    size: f32,
    is_new: bool,
}

#[derive(Clone, Copy)]
struct Trace {
    spots: [[f32; 2]; 2],
    is_first: bool,
}

struct Spark {
    at: [f32; 2],
    speed: [f32; 2],
    age: f32,
}

impl Default for LightPen {
    fn default() -> Self {
        Self {
            way: VecDeque::new(),
            sparks: Vec::new(),
            random: Random::new(4),
            x: None,
            turn: 0.,
            size: 3.,
            is_new: true,
        }
    }
}

impl LightPen {
    fn draw(&self, pen_place: usize, inks: [Ink; 2], stage: &Stage, sound: &Sound, tones: &Tones, pen: &mut Pen) {
        let count = self.way.len();
        for piece in 0..PIECES {
            let part = (piece + 1) as f32 / PIECES as f32;
            let (from, to) = (piece * count / PIECES, ((piece + 1) * count / PIECES).min(count.saturating_sub(1)));
            let mut shape = Shape::default();
            let mut last = usize::MAX;
            for at in (from..to).step_by(SKIPPED).chain([to]) {
                let Some(trace) = self.way.get(at) else {
                    break;
                };
                let is_broken = last == usize::MAX || (last + 1..=at).any(|at| self.way[at].is_first);
                let [x, y] = trace.spots[pen_place];
                if is_broken { shape.go(x, y) } else { shape.line(x, y) };
                last = at;
            }
            let ink = inks[1].mix(inks[0], part);
            if part > 0.4 {
                pen.trace(&shape, 7. * part, ink.clear(0.16 * part));
            }
            pen.trace(&shape, 0.6 + 2. * part, ink.light(0.5 * part.powi(3)).clear(part.powf(1.5)));
        }
        let Some([x, y]) = self.way.back().map(|trace| trace.spots[pen_place]) else {
            return;
        };
        pen.dot(x, y, 5. + sound.beat * 3., tones.0[0].clear(0.25));
        if stage.variant != STARRY {
            return pen.dot(x, y, 2.3, WHITE);
        }
        let star = (0..8).map(|corner| {
            let far = if corner % 2 == 1 { 1.3 } else { 5. + sound.beat * 6. };
            let (sin, cos) = (corner as f32 * FRAC_PI_4).sin_cos();
            [x + cos * far, y + sin * far]
        });
        pen.shape(&star.collect::<Vec<_>>(), WHITE);
    }
}

impl Visual for LightPen {
    fn step(&mut self, sound: &Sound, stage: &Stage) {
        let (width, height) = (stage.width, stage.height);
        let mut x = self.x.unwrap_or(width * 0.06);
        let moments = (stage.passed / MOMENT).ceil().max(1.);
        let moment = stage.passed / moments;
        let power = unit(sound.power * 2.2);
        for _ in 0..moments as usize {
            let way = moment * stage.choose(1., 0.45) * power;
            self.size = near(self.size, height * (0.1 + 0.32 * unit(sound.loudness * 1.05)), moment, 0.3);
            self.turn = (self.turn + way * 11.) % TAU;
            x += way * if width > 600. { 62. } else { 46. };
            if x > width + 20. {
                (x, self.is_new) = (-14., true);
            }
            if power > 0.02 {
                let spot = |turn: f32, size: f32| {
                    let (sin, cos) = turn.sin_cos();
                    [x + cos * size * 0.8, height / 2. + sin * size]
                };
                let spots = [spot(self.turn, self.size), spot(self.turn + 2.6, self.size * 0.9)];
                self.way.push_back(Trace { spots, is_first: std::mem::take(&mut self.is_new) });
            }
        }
        self.x = Some(x);
        let extra = self.way.len().saturating_sub((width * 0.42).max(220.) as usize * 4);
        self.way.drain(..extra);
        if let Some(trace) = self.way.back().filter(|_| sound.hit > 0.) {
            for _ in 0..7 {
                let (sin, cos) = (self.random.next() * TAU).sin_cos();
                let speed = 20. + self.random.next() * 42.;
                self.sparks.push(Spark { at: trace.spots[0], speed: [cos * speed, sin * speed], age: 0. });
            }
        }
        for spark in &mut self.sparks {
            spark.age += stage.passed * 2.;
            spark.at[0] += spark.speed[0] * stage.passed;
            spark.at[1] += spark.speed[1] * stage.passed;
            spark.speed[1] += 60. * stage.passed;
        }
        self.sparks.retain(|spark| spark.age < 1.);
        let extra = self.sparks.len().saturating_sub(MOST_SPARKS);
        self.sparks.drain(..extra);
    }

    fn paint(&self, sound: &Sound, stage: &Stage, tones: &Tones, pen: &mut Pen) {
        let [first, _, last] = tones.0;
        if stage.variant == DOUBLE {
            self.draw(1, [last, last.dark(0.3)], stage, sound, tones, pen);
        }
        self.draw(0, [first, last], stage, sound, tones, pen);
        for spark in &self.sparks {
            pen.dot(spark.at[0], spark.at[1], 1.1, first.light(0.4).clear(1. - spark.age));
        }
    }
}
