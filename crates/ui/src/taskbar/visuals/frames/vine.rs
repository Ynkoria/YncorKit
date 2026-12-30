use super::{Frame, Lap, Rim};
use crate::taskbar::visuals::kit::{near, unit};
use crate::taskbar::visuals::random::Random;
use crate::taskbar::visuals::shape::Shape;
use crate::taskbar::visuals::{Ink, Pen, Tones};
use std::f32::consts::TAU;
use yncorkit_audio::Sound;

const GROWING: u32 = 1;
const RARE: u32 = 2;

#[derive(Debug, Default)]
pub struct Vine {
    key: Option<[u32; 4]>,
    random: Random,
    leaves: Vec<Leaf>,
    time: f32,
    growth: Option<f32>,
}

#[derive(Debug)]
struct Leaf {
    along: f32,
    side: f32,
    size: f32,
    lean: f32,
    has_flower: bool,
    color: f32,
    level: f32,
    bloom: f32,
    open: f32,
}

fn sway(rim: &Rim, along: f32) -> f32 {
    let waves = (rim.long / (rim.thick * 4.2)).round();
    rim.thick * (0.5 + 0.13 * (along / rim.long * TAU * waves).sin())
}

impl Vine {
    fn plant(&mut self, lap: &Lap) {
        let rim = lap.rim;
        self.key = Some(lap.key());
        let mut random = Random::new(17);
        let each = if lap.variant == RARE { 1.05 } else { 0.5 };
        let count = (rim.long / (rim.thick * each)).round() as usize;
        let leaf = |place: usize| Leaf {
            along: (place as f32 + 0.3 * random.next()) / count as f32 * rim.long,
            side: if place % 2 == 1 { 1. } else { -1. },
            size: 0.75 + 0.45 * random.next(),
            lean: (random.next() - 0.5) * 0.6,
            has_flower: place % 7 == 3,
            color: random.next(),
            level: 0.,
            bloom: 0.,
            open: 0.,
        };
        self.leaves = (0..count).map(leaf).collect();
    }

    fn paint_stem(&self, rim: &Rim, is_back: bool, width: f32, ink: Ink, pen: &mut Pen) {
        for side in [1., -1.] {
            let ends = [0., self.growth.unwrap_or(1.)].map(|part| rim.from_below(part, side));
            let steps = rim.steps(ends[0].min(ends[1]), ends[0].max(ends[1]), rim.thick * 0.35);
            let deep = |along: f32| if is_back { rim.thick - sway(rim, along) } else { sway(rim, along) };
            for piece in steps.chunks(40).zip(steps.chunks(40).skip(1).map(|next| next[0]).map(Some).chain([None])) {
                let mut points = piece.0.to_vec();
                points.extend(piece.1);
                pen.trace_round(&rim.line(&points, deep), rim.thick * width, ink);
            }
        }
    }
}

impl Frame for Vine {
    fn step(&mut self, sound: &Sound, lap: &Lap) {
        if self.key != Some(lap.key()) {
            self.plant(lap);
        }
        let passed = lap.passed;
        self.time += passed * (0.5 + sound.bass);
        let place = sound.place.unwrap_or(1.);
        let wanted = if lap.variant == GROWING { unit(place * 1.05 + 0.03) } else { 1. };
        let growth = self.growth.get_or_insert(wanted);
        *growth += (wanted - *growth).clamp(-passed * 0.6, passed * 0.6);
        for leaf in &mut self.leaves {
            let high = lap.rim.height_of(leaf.along);
            let is_grown = high < *growth;
            let wanted = if is_grown { 0.45 + 0.62 * sound.band(high * 0.92) } else { 0. };
            leaf.level = near(leaf.level, wanted, passed, lap.choose(0.16, 0.6));
            if sound.hit > 0. && leaf.has_flower && is_grown && self.random.next() < 0.4 {
                leaf.bloom = 1.;
            }
            leaf.bloom *= (-passed / 2.4).exp();
            leaf.open = near(leaf.open, leaf.bloom, passed, 0.18);
        }
    }

    fn paint(&self, _: &Sound, lap: &Lap, tones: &Tones, pen: &mut Pen) {
        let (rim, thick) = (lap.rim, lap.rim.thick);
        let [light, middle, deep] = tones.0;
        self.paint_stem(rim, true, 0.05, deep.toward(0x181e18, 0.35).clear(0.9), pen);
        for leaf in self.leaves.iter().filter(|leaf| leaf.level >= 0.05) {
            let ink = tones.at(0.45 + 0.55 * leaf.color).toward(0x14281a, 0.12 + 0.2 * leaf.color);
            let long = thick * 0.46 * leaf.size * leaf.level;
            let turn = 0.95 + leaf.lean + 0.12 * (self.time * 2. + leaf.along * 0.02).sin();
            pen.put(rim, leaf.along, sway(rim, leaf.along), |pen| {
                pen.moved([0., 0.], turn * leaf.side, [1., leaf.side], |pen| {
                    for (side, ink) in [(-1., ink), (1., ink.mix(light, 0.38))] {
                        let mut half = Shape::default();
                        half.go(0., 0.)
                            .curve([long * 0.25, side * long * 0.5], [long * 0.75, side * long * 0.36], [long, 0.])
                            .close();
                        pen.fill(&half, ink);
                    }
                });
            });
        }
        self.paint_stem(rim, false, 0.075, deep.toward(0x181e18, 0.25), pen);
        for leaf in self.leaves.iter().filter(|leaf| leaf.has_flower && leaf.level >= 0.05) {
            let radius = thick * (0.09 + 0.17 * leaf.open);
            let turn = leaf.along + self.time * 0.1;
            pen.put(rim, leaf.along, sway(rim, leaf.along), |pen| {
                for petal in 0..5 {
                    let turn = turn + petal as f32 * TAU / 5.;
                    let (sin, cos) = turn.sin_cos();
                    let middle = [cos * radius * 0.72, sin * radius * 0.72];
                    pen.oval(middle, [radius * 0.72, radius * (0.22 + 0.3 * leaf.open)], turn, light.light(0.12));
                }
                pen.dot(0., 0., radius * 0.36, middle);
            });
        }
    }
}
