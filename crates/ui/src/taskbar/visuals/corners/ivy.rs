use super::tools::{QUARTER, on};
use super::{Figure, Spot};
use crate::taskbar::visuals::kit::{mix, near, unit};
use crate::taskbar::visuals::random::Random;
use crate::taskbar::visuals::shape::Shape;
use crate::taskbar::visuals::{Pen, Tones};
use std::f32::consts::TAU;
use yncorkit_audio::Sound;

const JOINTS: usize = 36;
const VINES: [(f32, f32, f32); 4] =
    [(0.06, 226., 0.42), (QUARTER - 0.06, 226., 0.42), (0.56, 205., 0.62), (1.02, 188., 0.62)];
const FALLING: u32 = 2;
const MOST_FLOWERS: usize = 12;
const LIFE: f32 = 3.;

#[derive(Debug, Default)]
pub struct Ivy {
    random: Random,
    vines: Vec<Vine>,
    flowers: Vec<Flower>,
    growth: f32,
    time: f32,
}

#[derive(Debug)]
struct Vine {
    joints: Vec<[f32; 2]>,
    leaves: Vec<Leaf>,
}

#[derive(Debug)]
struct Leaf {
    joint: usize,
    side: f32,
    long: f32,
    band: f32,
    lean: f32,
    color: f32,
}

#[derive(Debug)]
struct Flower {
    vine: usize,
    joint: usize,
    age: f32,
    size: f32,
    away: [f32; 2],
    turn: f32,
}

impl Ivy {
    fn plant(&mut self, spot: &Spot) {
        let mut random = Random::new(spot.seed(31, 7));
        let vines = VINES.map(|(way, long, sway)| {
            let phase = random.next() * 6.;
            let (mut joints, mut at) = (vec![[3., 3.]], [3_f32, 3.]);
            for joint in 0..JOINTS {
                let (sin, cos) = (way + sway * (joint as f32 * 0.34 + phase).sin()).sin_cos();
                let step = long / JOINTS as f32;
                at = [(at[0] + cos * step).max(3.), (at[1] + sin * step).max(3.)];
                joints.push(at);
            }
            let leaves = (2..JOINTS).step_by(2).map(|joint| Leaf {
                joint,
                side: if joint % 4 == 0 { -1. } else { 1. },
                long: 11. + 9. * random.next(),
                band: random.next() * 0.95,
                lean: random.next() * 0.5,
                color: random.next(),
            });
            Vine { leaves: leaves.collect(), joints }
        });
        (self.random, self.vines) = (random, vines.into());
        (self.time, self.growth) = (spot.place() * 2., 0.5);
    }

    fn at(&self, vine: usize, joint: f32, sound: &Sound) -> [f32; 2] {
        let joints = &self.vines[vine].joints;
        let first = (joint as usize).min(JOINTS);
        let [from, to] = [joints[first], joints[(first + 1).min(JOINTS)]];
        let far = (joint / JOINTS as f32).powi(2);
        let sway = (self.time + joint * 0.14 + vine as f32 * 1.7).sin() * far * (4. + 13. * sound.bass);
        let shift = [if vine == 0 { 0. } else { sway }, if vine == 1 { 0. } else { sway * 0.8 }];
        [0, 1].map(|side| mix(from[side], to[side], joint.fract()) + shift[side])
    }

    fn paint_vine(&self, vine: usize, sound: &Sound, tones: &Tones, pen: &mut Pen) {
        let end = self.growth * JOINTS as f32;
        let whole = end.ceil() as usize;
        let mut points: Vec<_> = (0..whole).map(|joint| self.at(vine, joint as f32, sound)).collect();
        points.push(self.at(vine, end, sound));
        if points.len() < 3 {
            return;
        }
        let ink = tones.0[2].dark(0.3);
        let thick = ((points.len() as f32 * 0.6) as usize).max(3);
        for (points, width) in [(&points[..thick], 3.2), (&points[..], 1.9)] {
            let mut stem = Shape::default();
            stem.smooth(points);
            pen.trace_round(&stem, width, ink);
        }
        for leaf in &self.vines[vine].leaves {
            let grown = unit((end - leaf.joint as f32) / 5.);
            if grown <= 0. {
                continue;
            }
            let [x, y] = self.at(vine, leaf.joint as f32, sound);
            let next = self.at(vine, leaf.joint as f32 + 1., sound);
            let level = sound.band(leaf.band);
            let turn = (next[1] - y).atan2(next[0] - x)
                + leaf.side * (0.85 - leaf.lean * 0.5 - 0.35 * level)
                + (self.time * 2. + leaf.joint as f32).sin() * 0.08;
            let long = leaf.long * grown * (0.72 + 0.6 * level);
            pen.foliage([x, y], turn, long, tones.at(0.35 + leaf.color * 0.6));
        }
    }

    fn paint_flower(&self, flower: &Flower, sound: &Sound, spot: &Spot, tones: &Tones, pen: &mut Pen) {
        let [x, y] = self.at(flower.vine, flower.joint as f32, sound);
        let leaving = unit((LIFE - flower.age) * 1.4);
        if spot.variant == FALLING {
            let at = [x + flower.away[0], y + flower.away[1]];
            let turn = flower.turn + (flower.age * 2.6).sin() * 0.9;
            return pen.foliage(at, turn, 12. * flower.size, tones.at(0.1 + flower.size * 0.3).clear(leaving));
        }
        let held = unit((self.growth * JOINTS as f32 - flower.joint as f32) / 3.);
        let size = unit(flower.age * 4.) * leaving * flower.size * held;
        for petal in 0..5 {
            let [across, down] = on(6.4 * size, petal as f32 / 5. * TAU + flower.turn);
            let ink = if petal % 2 == 1 { tones.0[0] } else { tones.0[0].light(0.3) };
            pen.dot(x + across, y + down, 5. * size, ink);
        }
        pen.dot(x, y, 3.4 * size, tones.0[1].dark(0.2));
    }
}

impl Figure for Ivy {
    fn step(&mut self, sound: &Sound, spot: &Spot) {
        if self.vines.is_empty() {
            self.plant(spot);
        }
        let passed = spot.passed;
        self.growth = near(self.growth, unit(0.46 + sound.power * 1.5), passed, spot.choose(0.9, 2.4));
        self.time += passed * (0.6 + sound.bass * 1.9);
        if sound.hit > 0. && spot.variant != 1 {
            for _ in 0..2 {
                let vine = ((self.random.next() * 4.) as usize).min(3);
                let room = (JOINTS as f32 * self.growth - 3.).max(0.);
                let joint = 2 + (self.random.next() * room) as usize;
                let size = 0.8 + 0.5 * self.random.next();
                let turn = self.random.next() * 6.;
                self.flowers.push(Flower { vine, joint, age: 0., size, away: [0., 0.], turn });
            }
        }
        for flower in &mut self.flowers {
            flower.age += passed;
            if spot.variant == FALLING {
                flower.away[1] += spot.down() * passed * (20. + flower.age * 18.);
                flower.away[0] += (flower.age * 3. + flower.turn).sin() * passed * 26.;
            }
        }
        self.flowers.retain(|flower| flower.age < LIFE);
        let extra = self.flowers.len().saturating_sub(MOST_FLOWERS);
        self.flowers.drain(..extra);
    }

    fn paint(&self, sound: &Sound, spot: &Spot, tones: &Tones, pen: &mut Pen) {
        for vine in 0..self.vines.len() {
            self.paint_vine(vine, sound, tones, pen);
        }
        for flower in &self.flowers {
            self.paint_flower(flower, sound, spot, tones, pen);
        }
    }
}
