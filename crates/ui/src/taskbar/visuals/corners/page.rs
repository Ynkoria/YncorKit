use super::{Figure, Spot};
use crate::taskbar::visuals::kit::{mix, near, unit};
use crate::taskbar::visuals::shape::Shape;
use crate::taskbar::visuals::{Ink, Paint, Pen, Tones};
use yncorkit_audio::Sound;

const STRIPED: u32 = 2;
const SHADOW: Ink = Ink { color: [0.047, 0.031, 0.055], alpha: 1. };

#[derive(Debug, Default)]
pub struct Page {
    lifts: [f32; 3],
    speeds: [f32; 3],
    lean: f32,
    time: Option<f32>,
}

#[derive(Clone, Copy)]
struct Peel {
    wide: f32,
    tall: f32,
    fold: [f32; 2],
    tip: [f32; 2],
}

impl Peel {
    fn new(wide: f32, tall: f32) -> Self {
        let both = wide * wide + tall * tall;
        let fold = [wide * tall * tall / both, wide * wide * tall / both];
        Self { wide, tall, fold, tip: fold.map(|side| side * 1.68) }
    }

    fn edge(&self, growth: f32, reach: f32) -> Shape {
        let (wide, tall, [x, y]) = (self.wide, self.tall, self.tip.map(|side| side * reach));
        let mut shape = Shape::default();
        shape
            .go(wide * growth, 0.)
            .bend([mix(wide, x, 0.62) * 1.03, y * 0.3], [x, y])
            .bend([x * 0.3, mix(tall, y, 0.62) * 1.03], [0., tall * growth]);
        shape
    }

    fn paint_under(&self, ink: Ink, pen: &mut Pen) {
        for (growth, reach, alpha) in [(1.07, 1.13, 0.16), (1.03, 1.06, 0.2)] {
            let mut shape = self.edge(growth, reach);
            pen.fill(shape.close(), SHADOW.clear(alpha));
        }
        let paint = Paint::Fade { from: [0., 0.], to: self.fold, first: ink, last: ink.dark(0.5) };
        pen.shape(&[[0., 0.], [self.wide, 0.], [0., self.tall]], paint);
    }

    fn paint_flap(&self, ink: Ink, pen: &mut Pen) {
        let paint = Paint::Fade { from: self.fold, to: self.tip, first: ink.dark(0.28), last: ink.light(0.3) };
        pen.fill(self.edge(1., 1.).close(), paint);
        let toward = |part: f32| [0, 1].map(|side| mix(self.fold[side], self.tip[side], part));
        let mut shine = Shape::default();
        shine.go(self.wide, 0.).bend(toward(0.4), [0., self.tall]).bend(toward(0.14), [self.wide, 0.]);
        pen.fill(&shine, ink.light(0.35).clear(0.55));
        pen.trace_round(&self.edge(1., 1.), 1.3, ink.light(0.6).clear(0.9));
    }

    fn paint_stripes(&self, sound: &Sound, tones: &Tones, pen: &mut Pen) {
        for stripe in 0..8 {
            let (part, at) = (stripe as f32 / 7., 0.16 + stripe as f32 * 0.1);
            let level = sound.band(1. - part * 0.95);
            let middle = [self.wide * at / 2., self.tall * at / 2.];
            let long = 0.12 + 0.8 * level;
            let half = [-middle[0] * long, middle[1] * long];
            let [from, to] = [-1., 1.].map(|way| [0, 1].map(|side| middle[side] + way * half[side]));
            pen.stick(from, to, 5.5, tones.at(part).clear(0.5 + 0.5 * level));
        }
    }
}

impl Figure for Page {
    fn step(&mut self, sound: &Sound, spot: &Spot) {
        let passed = spot.passed;
        self.lean = near(self.lean, sound.left - sound.right, passed, 0.3);
        *self.time.get_or_insert(spot.place()) += passed;
        let wanted = [sound.bass, sound.middle * 1.15, sound.treble * 1.3].map(unit);
        let pull = spot.choose(34., 16.);
        for _ in 0..3 {
            for ((lift, speed), wanted) in self.lifts.iter_mut().zip(&mut self.speeds).zip(wanted) {
                *speed += ((wanted - *lift) * pull - *speed * pull.sqrt() * 1.25) * passed / 3.;
                *lift += *speed * passed / 3.;
            }
        }
    }

    fn paint(&self, sound: &Sound, spot: &Spot, tones: &Tones, pen: &mut Pen) {
        let [light, middle, deep] = tones.0;
        let pages = if spot.variant == 0 { 3 } else { 1 };
        let flaps = [deep, middle, light];
        let unders = [middle.dark(0.1), light, deep.dark(0.35)];
        let mut shrink = 1.;
        let mut lifted = Vec::with_capacity(pages);
        for page in 0..pages {
            let size = (92. + 108. * self.lifts[page].clamp(0., 1.05)) * shrink;
            let time = self.time.unwrap_or_default();
            let lean = 1. + 0.18 * self.lean + 0.03 * (time * 1.3 + page as f32).sin();
            let peel = Peel::new(size * lean, size * (2. - lean));
            shrink *= 0.6;
            let is_striped = spot.variant == STRIPED;
            peel.paint_under(if is_striped { deep.dark(0.72) } else { unders[page] }, pen);
            if is_striped {
                peel.paint_stripes(sound, tones, pen);
            }
            lifted.push((peel, if spot.variant == 0 { flaps[page] } else { middle }));
        }
        for (peel, ink) in lifted {
            peel.paint_flap(ink, pen);
        }
    }
}
