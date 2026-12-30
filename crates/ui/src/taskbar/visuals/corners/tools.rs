use super::Spot;
use crate::taskbar::visuals::kit::unit;
use crate::taskbar::visuals::shape::Shape;
use crate::taskbar::visuals::{Ink, Pen};
use std::f32::consts::FRAC_PI_2;
use yncorkit_audio::Sound;

pub const QUARTER: f32 = FRAC_PI_2;
const MOST_WAVES: usize = 5;
const LAST_AGE: f32 = 1.3;

pub fn on(radius: f32, angle: f32) -> [f32; 2] {
    let (sin, cos) = angle.sin_cos();
    [cos * radius, sin * radius]
}

pub fn bent(from: [f32; 2], over: [f32; 2], to: [f32; 2], part: f32) -> [f32; 2] {
    let rest = 1. - part;
    [0, 1].map(|side| rest * rest * from[side] + 2. * part * rest * over[side] + part * part * to[side])
}

pub fn halfway(from: [f32; 2], to: [f32; 2]) -> [f32; 2] {
    [from[0].midpoint(to[0]), from[1].midpoint(to[1])]
}

#[derive(Clone, Copy, Debug)]
pub struct Wave {
    pub age: f32,
    pub force: f32,
}

#[derive(Debug, Default)]
pub struct Waves(pub Vec<Wave>);

impl Waves {
    pub fn step(&mut self, sound: &Sound, spot: &Spot, speed: f32) {
        if sound.hit > 0. {
            self.0.push(Wave { age: 0., force: sound.hit });
        }
        for wave in &mut self.0 {
            wave.age += spot.passed * speed * spot.choose(1., 0.5);
        }
        self.0.retain(|wave| wave.age < LAST_AGE);
        let extra = self.0.len().saturating_sub(MOST_WAVES);
        self.0.drain(..extra);
    }

    pub fn near(&self, at: f32, width: f32) -> f32 {
        let force = |wave: &Wave| {
            wave.force * (-((at - wave.age) / width).powi(2)).exp() * unit(LAST_AGE - wave.age)
        };
        self.0.iter().map(force).fold(0., f32::max)
    }
}

impl Pen<'_> {
    pub fn foliage(&mut self, at: [f32; 2], turn: f32, long: f32, ink: Ink) {
        self.moved(at, turn, [1., 1.], |pen| {
            for (side, ink) in [(1., ink), (-1., ink.dark(0.3))] {
                let mut half = Shape::default();
                half.go(0., 0.)
                    .curve([long * 0.02, side * long * 0.8], [long * 0.62, side * long * 0.62], [long * 1.2, 0.])
                    .close();
                pen.fill(&half, ink);
            }
            pen.stick([long * 0.1, 0.], [long * 0.95, 0.], 1., ink.light(0.45).clear(0.7 * ink.alpha));
        });
    }
}
