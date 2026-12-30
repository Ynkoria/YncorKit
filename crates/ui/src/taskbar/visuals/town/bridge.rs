use crate::taskbar::visuals::kit::{life, mix, near, unit, wrap};
use crate::taskbar::visuals::random::Random;
use crate::taskbar::visuals::{Paint, Pen, Stage, Tones, Visual};
use yncorkit_audio::Sound;

const ROAD: f32 = 33.;
const EACH: f32 = 6.;
const SPAN: f32 = 150.;
const MOST_CARS: usize = 40;
const STAYED: u32 = 1;
const ARCHED: u32 = 2;

pub struct Bridge {
    cars: Vec<Car>,
    random: Random,
    flow: f32,
}

struct Car {
    place: f32,
    is_far: bool,
    strength: f32,
    speed: f32,
}

impl Default for Bridge {
    fn default() -> Self {
        Self { cars: Vec::new(), random: Random::new(17), flow: 0. }
    }
}

fn rope(x: f32, span: f32, variant: u32) -> f32 {
    let away = wrap(x / span + 0.5, 1.) * 2. - 1.;
    match variant {
        ARCHED => ROAD - 26. * (1. - away * away).max(0.),
        STAYED => 0.,
        _ => ROAD - 3.5 - (ROAD - 9.5) * away * away,
    }
}

impl Bridge {
    fn lamps(&self, sound: &Sound, stage: &Stage, tones: &Tones, span: f32, pen: &mut Pen) {
        let width = stage.width;
        let ropes = (span / EACH).round();
        let count = (width / span * ropes).round() as usize;
        for place in 0..=count {
            let x = place as f32 * span / ropes;
            let level = sound.band(x / width * 0.96);
            let ink = tones.at(x / width);
            let lamp = if stage.variant == STAYED {
                let tower = ((x - span / 2.) / span).round() * span + span / 2.;
                let away = (x - tower).abs() / (span / 2.);
                if away < 0.06 {
                    continue;
                }
                let top = 5. + away * 9.;
                let line = ink.dark(0.62).mix(ink, level);
                pen.line(&[[tower, top], [x, ROAD]], 0.9 + level * 0.5, line, line);
                let part = 0.2 + 0.6 * unit(level);
                [mix(x, tower, part), mix(ROAD, top, part)]
            } else {
                let y = rope(x, span, stage.variant);
                if ROAD - y < 2. {
                    continue;
                }
                pen.rect([x - 0.45, y, 0.9, ROAD - y], 0., ink.dark(0.66).mix(ink, level * 0.85));
                [x, y]
            };
            if level > 0.1 {
                pen.dot(lamp[0], lamp[1], 2.6 + level * 3.4, ink.clear(0.24 * level));
            }
            let bulb = ink.dark(0.45).mix(ink.light(0.45), unit(level * 1.3));
            pen.dot(lamp[0], lamp[1], 1.2 + level * 1.1, bulb);
            if level > 0.2 {
                pen.rect([x - 0.8, ROAD + 6., 1.6, 2. + level * 7.], 0., ink.clear(0.3 * level));
            }
        }
    }

    fn towers(&self, sound: &Sound, stage: &Stage, tones: &Tones, span: f32, pen: &mut Pen) {
        let (stone, height) = (tones.0[1].dark(0.3), stage.height);
        let is_arched = stage.variant == ARCHED;
        for place in 0..=(stage.width / span).round() as usize {
            let x = place as f32 * span + if is_arched { 0. } else { span / 2. };
            if x > stage.width {
                break;
            }
            if is_arched {
                pen.rect([x - 3., ROAD, 6., height - ROAD], 0., stone);
                continue;
            }
            for side in [-3.6, 1.4] {
                pen.rect([x + side, 4., 2.2, height - 5.], 0., stone);
            }
            for y in [10., 20.] {
                pen.rect([x - 3.6, y, 7., 1.5], 0., stone);
            }
            pen.dot(x, 3., 1.5, tones.0[0].clear(0.4 + 0.6 * sound.beat));
        }
    }

    fn traffic(&self, stage: &Stage, tones: &Tones, pen: &mut Pen) {
        for car in &self.cars {
            let long = (26. + car.strength * 30.) * (0.25 + 0.75 * self.flow);
            let x = stage.width * if car.is_far { 1. - car.place } else { car.place };
            let tail = if car.is_far { x + long } else { x - long };
            let ink = if car.is_far { tones.0[0].light(0.35) } else { tones.0[1] };
            let y = ROAD + if car.is_far { 0.6 } else { 2.2 };
            let trail = |strength: f32| Paint::across(tail, x, ink.clear(0.), ink.clear(strength * car.strength));
            pen.rect([x.min(tail), y, long, 1.3], 0., trail(0.95));
            pen.dot(x, y + 0.6, 1.2, ink.light(0.5));
            let mirrored = ROAD + if car.is_far { 7. } else { 9.5 };
            pen.rect([x.min(tail), mirrored, long, 1.2], 0., trail(0.32));
        }
    }
}

impl Visual for Bridge {
    fn step(&mut self, sound: &Sound, stage: &Stage) {
        let life = life(sound);
        let width = stage.width;
        if sound.hit > 0. {
            let count = (width / 260.).round().max(1.) as usize;
            for _ in 0..count {
                for is_far in [false, true] {
                    let away = self.random.next() * 0.12 * if count > 1 { 6. } else { 1. };
                    let speed = (0.8 + self.random.next() * 0.5) * SPAN / width;
                    let strength = 0.55 + 0.45 * sound.hit;
                    self.cars.push(Car { place: -0.02 - away, is_far, strength, speed });
                }
            }
        }
        for car in &mut self.cars {
            car.place += stage.passed * car.speed * stage.choose(1., 0.5) * (0.12 + life);
        }
        self.cars.retain(|car| car.place < 1.35 && (life > 0.01 || car.place < 1.));
        let extra = self.cars.len().saturating_sub(MOST_CARS);
        self.cars.drain(..extra);
        self.flow = near(self.flow, life, stage.passed, 0.3);
    }

    fn paint(&self, sound: &Sound, stage: &Stage, tones: &Tones, pen: &mut Pen) {
        let (width, height) = (stage.width, stage.height);
        let span = width / (width / SPAN).round().max(1.);
        let water = [tones.0[2].dark(0.72).clear(0.9), tones.0[2].dark(0.9).clear(0.5)];
        pen.fading([0., ROAD + 3., width, height - ROAD - 3.], 0., water[0], water[1]);
        if stage.variant != STAYED {
            let points = (0..=(width / 3.) as usize + 1).map(|step| {
                let x = step as f32 * 3.;
                [x, rope(x, span, stage.variant)]
            });
            let iron = tones.0[1].dark(0.42);
            let points: Vec<_> = points.collect();
            pen.line(&points, if stage.variant == ARCHED { 2.4 } else { 1.5 }, iron, iron);
        }
        self.lamps(sound, stage, tones, span, pen);
        self.towers(sound, stage, tones, span, pen);
        pen.rect([0., ROAD, width, 3.6], 0., tones.0[2].dark(0.45));
        self.traffic(stage, tones, pen);
    }
}
