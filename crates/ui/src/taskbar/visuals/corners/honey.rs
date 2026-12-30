use super::tools::{QUARTER, on};
use super::{Figure, Spot};
use crate::taskbar::visuals::kit::{mix, near, unit};
use crate::taskbar::visuals::random::Random;
use crate::taskbar::visuals::shape::Shape;
use crate::taskbar::visuals::{Paint, Pen, Tones};
use std::f32::consts::{PI, TAU};
use yncorkit_audio::Sound;

const POINTS: usize = 26;
const MANY: u32 = 1;
const TWO_COLORS: u32 = 2;
const FLOOR: f32 = 230.;

#[derive(Debug, Default)]
pub struct Honey {
    random: Option<Random>,
    levels: [f32; POINTS],
    time: f32,
    bass: f32,
    power: f32,
    drops: Vec<Drop>,
    falls: Vec<Fall>,
    bubbles: Vec<Bubble>,
}

#[derive(Debug)]
struct Drop {
    x: f32,
    long: f32,
    size: f32,
    grows: bool,
}

#[derive(Debug)]
struct Fall {
    x: f32,
    long: f32,
    way: f32,
    speed: f32,
    size: f32,
}

#[derive(Debug)]
struct Bubble {
    x: f32,
    age: f32,
    size: f32,
}

impl Honey {
    fn surface(&self, growth: f32, phase: f32) -> Vec<[f32; 2]> {
        let point = |place: usize| {
            let angle = place as f32 / (POINTS - 1) as f32 * QUARTER;
            let side = (2. * angle).cos().abs().powf(1.7);
            let ripple = (angle * 7. - self.time * 2.1 + phase).sin() * (2. + 7. * self.bass);
            let body = 58. + 44. * self.bass + (56. + 58. * self.power) * side;
            on(growth * (body + 30. * self.levels[place] * (1. - side * 0.5) + ripple), angle)
        };
        (0..POINTS).map(point).collect()
    }

    fn step_drops(&mut self, spot: &Spot) {
        let passed = spot.passed;
        for drop in &mut self.drops {
            if !drop.grows {
                drop.long -= passed * 90.;
                continue;
            }
            drop.long += passed * spot.choose(46., 26.);
            if drop.long > 26. + 22. * drop.size {
                drop.grows = false;
                self.falls.push(Fall { x: drop.x, long: drop.long, way: 0., speed: 20., size: drop.size });
            }
        }
        self.drops.retain(|drop| drop.grows || drop.long > 0.);
        for fall in &mut self.falls {
            fall.speed += passed * 330.;
            fall.way += fall.speed * passed;
        }
        self.falls.retain(|fall| fall.way < FLOOR);
        let extra = self.falls.len().saturating_sub(10);
        self.falls.drain(..extra);
    }

    fn paint_drops(&self, surface: &[[f32; 2]], paint: Paint, tones: &Tones, pen: &mut Pen) {
        let shine = tones.0[0].light(0.4);
        for Drop { x, long, size, .. } in &self.drops {
            let (x, wide) = (*x, 13. * size);
            let [left, middle, right] = [x - wide, x, x + wide].map(|x| depth(surface, x));
            let (left, right) = (left - 7., right - 7.);
            let radius = (4. + 3. * size) * (long / 14.).clamp(0.3, 1.);
            let end = middle + long;
            let mut shape = Shape::default();
            shape
                .go(x - wide, left)
                .curve([x - wide * 0.35, left.max(middle - 4.)], [x - radius * 0.8, middle + long * 0.25], [x - radius, end])
                .arc([x, end], [radius, radius], 0., [PI, 0.])
                .curve([x + radius * 0.8, middle + long * 0.25], [x + wide * 0.35, right.max(middle - 4.)], [x + wide, right])
                .line(x, 0.);
            pen.fill(&shape, paint);
            pen.dot(x - radius * 0.3, end - 1., radius * 0.3, shine.clear(0.9));
        }
        for Fall { x, long, way, size, .. } in &self.falls {
            let (x, y, radius) = (*x, depth(surface, *x) + long + way, 4.6 + 2.4 * size);
            let alpha = unit((FLOOR + 2. - y) / 50.);
            let mut shape = Shape::default();
            shape
                .go(x, y - radius * 2.3)
                .bend([x + radius * 1.1, y - radius * 0.4], [x + radius, y])
                .arc([x, y], [radius, radius], 0., [0., PI])
                .bend([x - radius * 1.1, y - radius * 0.4], [x, y - radius * 2.3]);
            pen.fill(&shape, tones.0[1].clear(alpha));
            pen.dot(x - radius * 0.3, y, radius * 0.28, shine.clear(alpha));
        }
    }

    fn paint_bubbles(&self, surface: &[[f32; 2]], tones: &Tones, pen: &mut Pen) {
        let [light, middle, _] = tones.0;
        for Bubble { x, age, size } in &self.bubbles {
            let top = depth(surface, *x);
            let (x, y) = (x + (age * 9. + size * 5.).sin() * 4., age * (top + 95.));
            let radius = (5. + 6. * size) * (0.5 + age * 0.6);
            let is_inside = y < top;
            let alpha = if is_inside { 0.9 } else { unit((1. - age) * 3.) };
            let (edge, body) = if is_inside { (light, middle.light(0.3)) } else { (middle, light) };
            pen.dot(x, y, radius, body.clear(alpha * 0.3));
            pen.ring([x, y, radius], 1.8, edge.clear(alpha));
            pen.dot(x - radius * 0.35, y + radius * 0.35, radius * 0.22, light.light(0.4).clear(alpha));
        }
    }
}

fn depth(surface: &[[f32; 2]], x: f32) -> f32 {
    let crossing = |pair: &[[f32; 2]]| {
        let [from, to] = [pair[0], pair[1]];
        let is_between = (from[0] - x) * (to[0] - x) <= 0. && from[0] != to[0];
        is_between.then(|| mix(from[1], to[1], (x - from[0]) / (to[0] - from[0])))
    };
    surface.windows(2).filter_map(crossing).fold(0., f32::max)
}

fn pool(surface: &[[f32; 2]]) -> Shape {
    let mut shape = Shape::default();
    shape.go(0., 0.).smooth(surface).close();
    shape
}

impl Figure for Honey {
    fn step(&mut self, sound: &Sound, spot: &Spot) {
        let passed = spot.passed;
        self.time += passed * (0.8 + sound.bass * 1.6);
        self.bass = near(self.bass, sound.bass, passed, 0.3);
        self.power = near(self.power, sound.power, passed, 0.5);
        for (place, level) in self.levels.iter_mut().enumerate() {
            *level = near(*level, sound.band(0.04 + place as f32 / 25. * 0.6), passed, 0.2);
        }
        let random = self.random.get_or_insert_with(|| Random::new(spot.seed(17, 1)));
        let most = if spot.variant == MANY { 7 } else { 4 };
        if spot.nook.is_top() {
            if sound.hit > 0. && self.drops.len() < most {
                let (x, size) = (34. + 118. * random.next(), 0.75 + 0.5 * random.next());
                if self.drops.iter().all(|drop| (drop.x - x).abs() >= 22.) {
                    self.drops.push(Drop { x, long: 0., size, grows: true });
                }
            }
            self.step_drops(spot);
        } else {
            if sound.hit > 0. && self.bubbles.len() < most {
                let (x, size) = (24. + 100. * random.next(), 0.75 + 0.5 * random.next());
                self.bubbles.push(Bubble { x, age: 0., size });
            }
            for bubble in &mut self.bubbles {
                bubble.age += passed * spot.choose(0.55, 0.32);
            }
            self.bubbles.retain(|bubble| bubble.age < 1.);
        }
    }

    fn paint(&self, _: &Sound, spot: &Spot, tones: &Tones, pen: &mut Pen) {
        let [light, middle, deep] = tones.0;
        let surface = self.surface(1., 0.);
        let back = if spot.variant == TWO_COLORS { light.clear(0.85) } else { middle.clear(0.42) };
        pen.fill(&pool(&self.surface(1.17, 1.6)), back);
        let paint = Paint::Fade { from: [150., 150.], to: [0., 0.], first: middle, last: deep.dark(0.18) };
        pen.fill(&pool(&surface), paint);
        if spot.nook.is_top() {
            self.paint_drops(&surface, paint, tones, pen);
        } else {
            self.paint_bubbles(&surface, tones, pen);
        }
        let rim: Vec<_> = surface[3..23].iter().map(|point| point.map(|side| side * 0.93)).collect();
        let mut line = Shape::default();
        line.smooth(&rim);
        pen.trace_round(&line, 2.4, light.light(0.25).clear(0.9));
        pen.oval(on(44. + self.bass * 24., 0.95), [8., 3.6], 2.5 % TAU, light.light(0.5).clear(0.85));
    }
}
