use super::{Frame, Lap, Rim, follow, newest};
use crate::taskbar::visuals::kit::unit;
use crate::taskbar::visuals::random::Random;
use crate::taskbar::visuals::shape::Shape;
use crate::taskbar::visuals::{Pen, Tones, WHITE};
use std::f32::consts::{FRAC_PI_2, PI, TAU};
use yncorkit_audio::Sound;

const SHARP: u32 = 1;
const CORNERS: u32 = 2;
const WAYS: [f32; 7] = [5., 13., 24., 45., 66., 77., 85.];
const REACH: [f32; 4] = [4.6, 3.4, 2.1, 1.2];

#[derive(Debug, Default)]
pub struct Frost {
    key: Option<[u32; 4]>,
    random: Random,
    needles: Vec<Needle>,
    along_edge: usize,
    glints: Vec<Glint>,
}

#[derive(Debug)]
struct Needle {
    along: f32,
    lean: f32,
    size: f32,
    corner: Option<Ray>,
    growth: f32,
    band: f32,
    color: f32,
}

#[derive(Clone, Copy, Debug)]
struct Ray {
    at: [f32; 2],
    way: f32,
    long: f32,
}

#[derive(Debug)]
struct Glint {
    along: f32,
    deep: f32,
    left: f32,
    size: f32,
}

impl Needle {
    fn is_seen(&self, rim: &Rim, pen: &Pen) -> bool {
        self.corner.map_or_else(
            || pen.sees(rim.spot(self.along, rim.thick * 0.5), rim.thick * 0.8),
            |ray| pen.sees(ray.at, ray.long * 1.1),
        )
    }
}

impl Frost {
    fn freeze(&mut self, lap: &Lap) {
        self.key = Some(lap.key());
        self.glints.clear();
        let (rim, thick, mut random) = (lap.rim, lap.rim.thick, Random::new(31));
        let count = (rim.long / (thick * if lap.variant == SHARP { 0.42 } else { 0.62 })).round() as usize;
        self.needles.clear();
        for place in 0..count {
            let along = (place as f32 + 0.6 * random.next()) / count as f32 * rim.long;
            let away = |corner: f32| (along - corner).abs().min(rim.long - (along - corner).abs());
            let away = rim.corners().into_iter().map(away).fold(f32::MAX, f32::min) / thick;
            if lap.variant == CORNERS && away > 7. {
                continue;
            }
            let fade = if lap.variant == CORNERS { (1.15 - away * 0.12).clamp(0.2, 1.) } else { 1. };
            self.needles.push(Needle {
                along,
                lean: (random.next() - 0.5) * if lap.variant == SHARP { 0.5 } else { 0.9 },
                size: (0.42 + 0.4 * random.next()) * fade + 0.25 * (-away * 0.4).exp(),
                corner: None,
                growth: 0.4,
                band: random.next(),
                color: random.next(),
            });
        }
        self.along_edge = self.needles.len();
        for (corner, (at, _)) in rim.each_corner().into_iter().enumerate() {
            for (place, way) in WAYS.into_iter().enumerate() {
                let way = way.to_radians();
                let most = 0.93 * thick / way.min(FRAC_PI_2 - way).sin();
                let long = most.min(thick * REACH[place.min(6 - place)] * (0.85 + 0.3 * random.next()));
                let way = way + corner as f32 * FRAC_PI_2;
                self.needles.push(Needle {
                    along: 0.,
                    lean: 0.,
                    size: 1.,
                    corner: Some(Ray { at, way, long }),
                    growth: 0.4,
                    band: random.next(),
                    color: random.next(),
                });
            }
        }
        self.random = random;
    }

    fn paint_sharp(&self, rim: &Rim, tones: &Tones, pen: &mut Pen) {
        let thick = rim.thick;
        for needle in &self.needles {
            if !needle.is_seen(rim, pen) {
                continue;
            }
            let wide = thick * (0.09 + 0.09 * needle.band);
            let [left, middle, right, tip] = if let Some(Ray { at: [x, y], way, long }) = needle.corner {
                let ((sin, cos), long, wide) = (way.sin_cos(), long * (0.3 + 0.85 * needle.growth).min(1.), wide * 1.3);
                [[x - sin * wide, y + cos * wide], [x, y], [x + sin * wide, y - cos * wide], [x + cos * long, y + sin * long]]
            } else {
                let long = thick * (needle.size * needle.growth * 1.15).min(0.97);
                let foot = |side: f32| rim.spot(needle.along + side * wide, 0.);
                [foot(-1.), foot(0.), foot(1.), rim.spot(needle.along + needle.lean * long * 0.35, long)]
            };
            let ink = tones.at(needle.color * 0.8);
            pen.shape(&[left, middle, tip], ink.light(0.55).clear(0.85));
            pen.shape(&[middle, right, tip], ink.toward(0x282850, 0.15).clear(0.75));
        }
    }

    fn paint_flower(&self, needle: &Needle, rim: &Rim, tones: &Tones, pen: &mut Pen) {
        let thick = rim.thick;
        let ink = tones.at((needle.color * 3.).floor() * 0.38).light(0.35).clear(0.92);
        let ([x, y], way, long) = if let Some(Ray { at, way, long }) = needle.corner {
            (at, way, long * (0.3 + 0.85 * needle.growth).min(1.))
        } else {
            let (at, turn) = rim.at(needle.along, 0.);
            (at, turn + FRAC_PI_2 + needle.lean * 0.7, thick * (needle.size * needle.growth * 1.3).min(0.95))
        };
        let (sin, cos) = way.sin_cos();
        pen.stick([x, y], [x + cos * long, y + sin * long], thick * 0.055, ink);
        let branches = if needle.corner.is_some() { ((long / thick * 4.).round() as usize).max(5) } else { 5 };
        let mut twigs = Shape::default();
        for branch in 1..branches {
            let part = branch as f32 / branches as f32 + 0.03;
            let [across, down] = [(cos * long * part).abs(), (sin * long * part).abs()];
            let twig = if needle.corner.is_some() {
                (thick * 0.36 * (1.1 - part)).min((thick * 0.96 - across.min(down)).max(0.))
            } else {
                long * 0.34 * (1. - part * 0.75) * unit(needle.growth * 1.4)
            };
            let from = [x + cos * long * part, y + sin * long * part];
            for side in [-1.02, 1.02] {
                let (sin, cos) = (way + side).sin_cos();
                twigs.go(from[0], from[1]).line(from[0] + cos * twig, from[1] + sin * twig);
            }
        }
        pen.trace_round(&twigs, thick * 0.035, ink);
    }

    fn paint_base(&self, rim: &Rim, tones: &Tones, pen: &mut Pen) {
        let thick = rim.thick;
        let steps = rim.steps(0., rim.long, thick * 0.5);
        let waves = [0.31, 0.83].map(|often| (rim.long / thick * often).round());
        for (deep, alpha) in [(0.2, 0.16), (0.1, 0.32)] {
            let inner = |along: f32| {
                let turn = along / rim.long * TAU;
                thick * (deep + 0.05 * (turn * waves[0]).sin() + 0.04 * (turn * waves[1]).sin())
            };
            let ink = tones.at(0.4).light(0.6).clear(alpha);
            for piece in 0..steps.len().div_ceil(40) {
                let steps = &steps[piece * 40..((piece + 1) * 40 + 1).min(steps.len())];
                if steps.len() > 1 {
                    pen.fill(&rim.ribbon(steps, |_| 0., |step| inner(steps[step])), ink);
                }
            }
        }
    }
}

impl Frame for Frost {
    fn step(&mut self, sound: &Sound, lap: &Lap) {
        if self.key != Some(lap.key()) {
            self.freeze(lap);
        }
        let is_quiet = sound.is_quiet();
        for needle in &mut self.needles {
            let heard = sound.band(0.3 + 0.68 * ((needle.band * 5. + 0.1) % 1.));
            let wanted = if is_quiet { 0.22 } else { (0.34 + 0.8 * heard).min(1.05) };
            follow(&mut needle.growth, wanted, lap.passed, [lap.choose(0.16, 1.2), lap.choose(0.9, 1.2)]);
        }
        if sound.hit > 0. && self.along_edge > 0 {
            for _ in 0..if lap.is_calm { 4 } else { 12 } {
                let place = ((self.random.next() * self.along_edge as f32) as usize).min(self.along_edge - 1);
                self.glints.push(Glint {
                    along: self.needles[place].along,
                    deep: lap.rim.thick * (0.2 + 0.6 * self.random.next()),
                    left: 1.,
                    size: 0.09 + 0.12 * self.random.next(),
                });
            }
        }
        self.glints.iter_mut().for_each(|glint| glint.left -= lap.passed * 1.3);
        self.glints.retain(|glint| glint.left > 0.);
        newest(&mut self.glints, 60);
    }

    fn paint(&self, _: &Sound, lap: &Lap, tones: &Tones, pen: &mut Pen) {
        let (rim, thick) = (lap.rim, lap.rim.thick);
        if lap.variant != CORNERS {
            self.paint_base(rim, tones, pen);
        }
        if lap.variant == SHARP {
            self.paint_sharp(rim, tones, pen);
        } else {
            let seen: Vec<_> = self.needles.iter().filter(|needle| needle.is_seen(rim, pen)).collect();
            seen.into_iter().for_each(|needle| self.paint_flower(needle, rim, tones, pen));
        }
        for glint in &self.glints {
            let radius = thick * glint.size * (PI * unit(glint.left)).sin();
            pen.sparkle(rim.spot(glint.along, glint.deep), radius, WHITE.clear(0.95));
        }
    }
}
