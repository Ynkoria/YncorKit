use super::{Frame, Lap, Rim, follow, newest};
use crate::taskbar::visuals::kit::unit;
use crate::taskbar::visuals::random::Random;
use crate::taskbar::visuals::shape::Shape;
use crate::taskbar::visuals::{Pen, Tones};
use std::f32::consts::PI;
use yncorkit_audio::Sound;

const DUST: u32 = 1;
const GATES: u32 = 2;

#[derive(Debug, Default)]
pub struct Warp {
    key: Option<[u32; 4]>,
    streaks: Vec<Streak>,
    gates: Vec<f32>,
    power: f32,
    since: f32,
}

#[derive(Debug)]
struct Streak {
    along: f32,
    far: f32,
    speed: f32,
    color: f32,
}

fn way_out(rim: &Rim, [x, y]: [f32; 2]) -> [f32; 2] {
    let (across, down) = (x - rim.width / 2., y - rim.height / 2.);
    let far = across.hypot(down).max(1.);
    let edge = |value: f32, whole: f32| {
        if value <= rim.thick { -1. } else if value >= whole - rim.thick { 1. } else { 0. }
    };
    let out: [f32; 2] = [edge(x, rim.width), edge(y, rim.height)];
    let long = out[0].hypot(out[1]).max(1.);
    [out[0] / long * 0.86 + across / far * 0.35, out[1] / long * 0.86 + down / far * 0.35]
}

impl Frame for Warp {
    fn step(&mut self, sound: &Sound, lap: &Lap) {
        let (rim, passed) = (lap.rim, lap.passed);
        follow(&mut self.power, sound.power, passed, [0.25, 0.7]);
        if self.key != Some(lap.key()) {
            self.key = Some(lap.key());
            let (mut random, count) = (Random::new(8), (rim.long / (rim.thick * 0.2)).round() as usize);
            let streak = |place: usize| Streak {
                along: (place as f32 + random.next()) / count as f32 * rim.long,
                far: random.next(),
                speed: 0.6 + 0.8 * random.next(),
                color: random.next(),
            };
            self.streaks = (0..count).map(streak).collect();
        }
        let speed = lap.choose(0.3, 0.18) + lap.choose(1.7, 0.4) * self.power;
        self.streaks.iter_mut().for_each(|streak| streak.far = (streak.far + passed * streak.speed * speed) % 1.);
        self.since += passed;
        if sound.hit > 0. && self.since > 0.2 {
            self.since = 0.;
            self.gates.push(0.);
        }
        self.gates.iter_mut().for_each(|gate| *gate += passed / lap.choose(1.05, 2.2));
        self.gates.retain(|gate| *gate < 1.);
        newest(&mut self.gates, 8);
    }

    fn paint(&self, sound: &Sound, lap: &Lap, tones: &Tones, pen: &mut Pen) {
        let (rim, thick) = (lap.rim, lap.rim.thick);
        if lap.variant == GATES {
            for gate in &self.gates {
                let near = gate.powf(1.5);
                let inset = thick * (1. - near) * 0.96;
                let mut shape = Shape::default();
                shape
                    .points(&[
                        [inset, inset],
                        [rim.width - inset, inset],
                        [rim.width - inset, rim.height - inset],
                        [inset, rim.height - inset],
                    ])
                    .close();
                let alpha = 0.95 * (PI * unit(gate * 0.9 + 0.08)).sin();
                pen.trace(&shape, thick * (0.03 + 0.11 * near), tones.at(*gate).clear(alpha));
            }
        }
        for streak in &self.streaks {
            if lap.variant == GATES && (streak.color * 50.) % 1. > 0.45 {
                continue;
            }
            let far = streak.far.powf(1.6);
            let ink = tones.at((streak.color * 6.).floor() / 5.).light(0.18).clear(0.95);
            let [x, y] = rim.spot(streak.along, thick * 0.94 * (1. - far));
            let level = sound.band(rim.height_of(streak.along) * 0.9);
            if lap.variant == DUST {
                pen.dot(x, y, thick * (0.03 + 0.085 * far) * (0.6 + 0.7 * level), ink);
                continue;
            }
            let long = thick * (0.08 + far * (0.35 + 1.1 * self.power) * (0.45 + 0.9 * level));
            let [across, down] = way_out(rim, [x, y]);
            let width = thick * if far > 0.42 { 0.075 } else { 0.04 };
            pen.stick([x, y], [x + across * long, y + down * long], width, ink);
        }
    }
}
