use super::{Frame, Lap, follow, newest};
use crate::taskbar::visuals::kit::unit;
use crate::taskbar::visuals::random::Random;
use crate::taskbar::visuals::{Pen, Tones};
use yncorkit_audio::Sound;

const FACING: u32 = 1;
const SWARM: u32 = 2;
const TAIL: usize = 24;

#[derive(Debug, Default)]
pub struct Comet {
    random: Random,
    variant: Option<u32>,
    stars: Vec<Star>,
    sparks: Vec<Spark>,
    power: f32,
}

#[derive(Debug)]
struct Star {
    place: f32,
    way: f32,
    size: f32,
    deep: f32,
}

#[derive(Debug)]
struct Spark {
    along: f32,
    deep: f32,
    speed: [f32; 2],
    left: f32,
    size: f32,
}

impl Comet {
    fn rise(&mut self, variant: u32) {
        self.variant = Some(variant);
        self.sparks.clear();
        let random = &mut self.random;
        self.stars = match variant {
            0 => vec![Star { place: 0.1, way: 1., size: 1., deep: 0.5 }],
            FACING => [(0.02, 1.), (0.52, -1.)].map(|(place, way)| Star { place, way, size: 1., deep: 0.5 }).into(),
            _ => (0..5)
                .map(|star| Star {
                    place: 0.1 + star as f32 * 0.13 + random.next() * 0.05,
                    way: 1.,
                    size: 0.75 + random.next() * 0.5,
                    deep: 0.25 + 0.5 * random.next(),
                })
                .collect(),
        };
    }
}

impl Frame for Comet {
    fn step(&mut self, sound: &Sound, lap: &Lap) {
        if self.variant != Some(lap.variant) {
            self.rise(lap.variant);
        }
        let (passed, thick) = (lap.passed, lap.rim.thick);
        follow(&mut self.power, sound.power, passed, [0.25, 0.7]);
        let random = &mut self.random;
        for star in &mut self.stars {
            let speed = lap.choose(0.05, 0.03) + lap.choose(0.16, 0.03) * self.power;
            star.place = (star.place + star.way * passed * star.size * speed).rem_euclid(1.);
            let along = star.place * lap.rim.long;
            let mut spark = |spread: [f32; 3], left: f32, size: [f32; 2]| Spark {
                along,
                deep: (star.deep + (random.next() - 0.5) * spread[0]) * thick,
                speed: [star.way * thick * (spread[1] + spread[2] * random.next()), (random.next() - 0.5) * thick * 1.2],
                left,
                size: size[0] + size[1] * random.next(),
            };
            if !sound.is_quiet() && spark([0.; 3], 0., [0., 1.]).size < passed * (6. + 30. * self.power) {
                self.sparks.push(spark([0.25, 0.4, 1.], 1., [0.03, 0.04]));
            }
            if sound.hit > 0. {
                let count = if lap.variant == SWARM { 3 } else { 9 };
                self.sparks.extend((0..count).map(|_| spark([0., 1., 3.], 1.2, [0.04, 0.05])));
            }
        }
        for spark in &mut self.sparks {
            spark.left -= passed * 1.1;
            spark.deep = (spark.deep + spark.speed[1] * passed).clamp(thick * 0.08, thick * 0.92);
            spark.along += spark.speed[0] * passed;
        }
        self.sparks.retain(|spark| spark.left > 0.);
        newest(&mut self.sparks, 150);
    }

    fn paint(&self, sound: &Sound, lap: &Lap, tones: &Tones, pen: &mut Pen) {
        let (rim, thick) = (lap.rim, lap.rim.thick);
        pen.trace(&rim.rail(0.5), thick * 0.035, tones.0[2].clear(0.5));
        for spark in &self.sparks {
            let left = unit(spark.left);
            pen.spot(rim.spot(spark.along, spark.deep), thick * spark.size, tones.at(1. - left).clear(left));
        }
        for star in &self.stars {
            let shorter = if lap.variant == SWARM { 0.55 } else { 1. };
            let long = rim.long * (0.09 + 0.24 * self.power) * star.size * shorter;
            let head = star.place * rim.long;
            for layer in (1..=9).rev() {
                let part = layer as f32 / 9.;
                let reach = part.powf(1.5) * long;
                let steps: Vec<_> =
                    (0..=TAIL).map(|step| head - star.way * reach * step as f32 / TAIL as f32).collect();
                let half = |step: usize| {
                    let along = step as f32 / TAIL as f32;
                    thick * 0.17 * star.size * unit(1. - reach * along / long).powf(0.8) * (1. - along.powi(6))
                };
                let middle = star.deep * thick;
                let shape = rim.ribbon(&steps, |step| middle - half(step), |step| middle + half(step));
                pen.fill(&shape, tones.at(part).clear(0.17 + 0.3 * (1. - part)));
            }
            let (at, light) = (rim.spot(head, star.deep * thick), tones.0[0]);
            let radius = thick * 0.17 * star.size * (1. + sound.beat * 0.25);
            let most = star.deep.min(1. - star.deep) * thick;
            for (grown, alpha) in [(2.6, 0.12), (1.75, 0.2), (1.2, 0.5)] {
                pen.spot(at, (radius * grown).min(most), light.clear(alpha));
            }
            pen.spot(at, radius, light.light(0.75));
        }
    }
}
