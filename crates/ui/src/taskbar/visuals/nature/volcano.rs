use super::flow::{Flow, Layout, NIGHT, ease};
use crate::taskbar::visuals::kit::{mix, unit};
use crate::taskbar::visuals::random::Random;
use crate::taskbar::visuals::shape::Shape;
use crate::taskbar::visuals::{Ink, Paint, Pen, Stage, Tones, Visual};
use std::f32::consts::PI;
use yncorkit_audio::Sound;

const SMOKY: u32 = 1;
const RANGE: u32 = 2;
const ASH: u32 = 0x5a545c;
const MOST_EMBERS: usize = 170;
const MOST_PUFFS: usize = 70;

#[derive(Default)]
pub struct Volcano {
    flow: Flow,
    layout: Layout,
    random: Random,
    peaks: Vec<Peak>,
    cracks: Vec<Crack>,
    embers: Vec<Ember>,
    puffs: Vec<Puff>,
    stream: f32,
    beats: usize,
}

struct Peak {
    x: f32,
    wide: f32,
    tall: f32,
    part: f32,
    level: f32,
    due: f32,
    smoke: f32,
}

struct Crack {
    x: f32,
    wide: f32,
    part: f32,
    level: f32,
    rise: f32,
}

struct Ember {
    at: [f32; 2],
    speed: [f32; 2],
    size: f32,
    age: f32,
    life: f32,
}

struct Puff {
    x: f32,
    y: f32,
    radius: f32,
    drift: f32,
    age: f32,
}

impl Volcano {
    fn lay_out(&mut self, stage: &Stage) {
        let (width, random) = (stage.width, &mut self.random);
        let is_range = stage.variant == RANGE;
        let count = stage.count(if is_range { 105. } else { 330. }, 1);
        let apart = width / count as f32;
        let peak = |place: usize| Peak {
            x: (place as f32 + 0.5) * apart,
            wide: if is_range { (apart * 0.86).min(88.) } else { (width * 0.52).min(150.) },
            tall: if is_range { 17. + (place * 2 % 3) as f32 * 4. } else { 23. },
            part: (place as f32 + 0.5) / count as f32,
            level: 0.,
            due: 0.,
            smoke: 0.,
        };
        self.peaks = (0..count).map(peak).collect();
        self.embers.clear();
        self.puffs.clear();
        self.cracks.clear();
        let (apart, mut x) = ((width / 90.).max(13.), 0.);
        while x < width {
            let wide = apart * (0.7 + random.next() * 0.7);
            self.cracks.push(Crack { x, wide, part: x / width, level: 0., rise: random.next() });
            x += wide;
        }
    }

    fn erupt(embers: &mut Vec<Ember>, random: &mut Random, peak: &Peak, count: usize, force: f32, height: f32) {
        for _ in 0..count {
            let up = 24. + 46. * force * (0.35 + 0.65 * random.next());
            embers.push(Ember {
                at: [peak.x + (random.next() - 0.5) * 5., height - 6. - peak.tall],
                speed: [(random.next() - 0.5) * (58. + 50. * force), -up],
                size: 1. + random.next() * 1.1,
                age: 0.,
                life: 0.8 + random.next() * 0.5,
            });
        }
    }

    fn peak(&self, peak: &Peak, stage: &Stage, tones: &Tones, pen: &mut Pen) {
        let [light, warm, deep] = tones.0;
        let (x, level, foot, half) = (peak.x, peak.level, stage.height - 6., peak.wide / 2.);
        let top = foot - peak.tall;
        pen.dot(x, top, 9. + 8. * level, warm.clear(0.1 + 0.16 * level));
        pen.dot(x, top, 5. + 4. * level, light.clear(0.12 + 0.22 * level));
        let waist = foot - peak.tall * 0.28;
        let mut shape = Shape::default();
        shape
            .go(x - half, foot + 2.)
            .bend([x - half * 0.36, waist], [x - 6., top])
            .bend([x, top + 3.], [x + 6., top])
            .bend([x + half * 0.36, waist], [x + half, foot + 2.])
            .close();
        pen.fill(&shape, Paint::down(top, foot, deep.toward(NIGHT, 0.48), deep.toward(NIGHT, 0.82)));
        for [side, spread] in [[-1., 0.5], [1., 0.26], [1., 0.66]] {
            let way: [[f32; 2]; 9] = std::array::from_fn(|place| {
                let part = place as f32 / 8.;
                let bend = (part * 9. + side * spread * 7.).sin() * 1.5 * part;
                let across = side * (2.5 + half * spread * part.powf(1.7)) + bend;
                [x + across, mix(top + 1.5, foot + 1., part)]
            });
            let crust = warm.mix(deep, 0.3).clear(0.35 + 0.5 * level);
            pen.trace_round(&Shape::line_of(&way), 2.6, crust);
            for (place, pair) in way.windows(2).enumerate() {
                let glow = 0.5 + 0.5 * (place as f32 * 1.5 - self.stream * 7. + spread * 9.).sin();
                let ink = light.light(0.3).clear((0.1 + 0.9 * level) * glow * glow);
                pen.trace_round(&Shape::line_of(pair), 1.6, ink);
            }
        }
        pen.oval([x, top + 0.6], [5.6, 1.7], 0., light.light(0.4).clear(0.4 + 0.6 * level));
    }

    fn ground(&self, stage: &Stage, tones: &Tones, pen: &mut Pen) {
        let [light, warm, deep] = tones.0;
        let (width, height, foot) = (stage.width, stage.height, stage.height - 6.);
        let mut shape = Shape::default();
        shape.go(0., height).line(0., foot);
        for crack in &self.cracks {
            shape.line(crack.x + crack.wide * 0.5, foot - 0.2 - 1.8 * crack.rise);
        }
        shape.line(width, foot).line(width, height).close();
        pen.fill(&shape, deep.toward(NIGHT, 0.74));
        for (place, crack) in self.cracks.iter().enumerate() {
            let next = self.cracks.get(place + 1).map_or([width, 0.5], |next| [next.x, next.rise]);
            let deep = |rise: f32| height - 1.2 - 3.4 * rise;
            let turn = |rise: f32, down: f32, up: f32| if rise > 0.5 { down } else { up };
            let way = Shape::line_of(&[
                [crack.x, deep(crack.rise)],
                [crack.x + crack.wide * 0.38, deep(crack.rise) + turn(crack.rise, 1.8, -1.6)],
                [crack.x + crack.wide * 0.62, deep(next[1]) + turn(next[1], 1.2, -1.2)],
                [next[0], deep(next[1])],
            ]);
            let level = crack.level;
            pen.trace_round(&way, 2.4 + 2. * level, warm.clear(0.12 + 0.35 * level));
            pen.trace_round(&way, 1.2 + 0.9 * level, light.light(0.35 * level).clear(0.28 + 0.72 * level));
        }
    }
}

impl Visual for Volcano {
    fn step(&mut self, sound: &Sound, stage: &Stage) {
        if self.layout.changed(stage) {
            self.lay_out(stage);
        }
        let passed = self.flow.step(sound, stage, 1.);
        for crack in &mut self.cracks {
            crack.level = ease(crack.level, sound.band(crack.part), stage, [0.05, 0.4]);
        }
        self.stream += passed * (0.35 + sound.bass * 1.6);
        let (is_range, height) = (stage.variant == RANGE, stage.height);
        for (place, peak) in self.peaks.iter_mut().enumerate() {
            let wanted = if is_range { sound.band(peak.part * 0.8) } else { sound.bass };
            peak.level = ease(peak.level, wanted, stage, [0.05, 0.4]);
            peak.due += passed * (3. + 30. * peak.level);
            while peak.due > 1. {
                peak.due -= 1.;
                if peak.level > 0.12 {
                    Self::erupt(&mut self.embers, &mut self.random, peak, 1, peak.level * 0.8, height);
                }
            }
            if sound.hit > 0. && (!is_range || (self.beats + place).is_multiple_of(2)) {
                let count = if is_range { 6 } else { 12 };
                Self::erupt(&mut self.embers, &mut self.random, peak, count, sound.hit, height);
            }
            peak.smoke += passed * if stage.variant == SMOKY { 7. } else { 2.6 };
            if peak.smoke > 1. {
                peak.smoke = 0.;
                let drift = self.random.next() - 0.5;
                self.puffs.push(Puff { x: peak.x, y: height - 8. - peak.tall, radius: 3., drift, age: 0. });
            }
        }
        self.beats += usize::from(sound.hit > 0.);
        let rest = self.flow.rest(stage);
        for ember in &mut self.embers {
            ember.speed[1] += 112. * passed;
            ember.at[0] += ember.speed[0] * passed;
            ember.at[1] += ember.speed[1] * passed;
            ember.age += passed / ember.life * 0.8 + rest * 0.6;
        }
        self.embers.retain(|ember| ember.age < 1. && ember.at[1] <= height - 7.);
        let extra = self.embers.len().saturating_sub(MOST_EMBERS);
        self.embers.drain(..extra);
        for puff in &mut self.puffs {
            puff.y -= passed * (9. + 6. * puff.age);
            puff.x += passed * (13. + puff.drift * 8.);
            puff.radius += passed * 4.5;
            puff.age += passed * 0.42;
        }
        self.puffs.retain(|puff| puff.age < 1.);
        let extra = self.puffs.len().saturating_sub(MOST_PUFFS);
        self.puffs.drain(..extra);
    }

    fn paint(&self, _: &Sound, stage: &Stage, tones: &Tones, pen: &mut Pen) {
        let [light, warm, deep] = tones.0;
        let thick = if stage.variant == SMOKY { 0.34 } else { 0.2 };
        for puff in &self.puffs {
            let ink: Ink = deep.toward(ASH, 0.55).mix(warm, 0.5 * (1. - puff.age).powi(3));
            let seen = thick * (PI * (puff.age + 0.12).min(1.)).sin();
            pen.dot(puff.x, puff.y, puff.radius, ink.clear(seen));
        }
        for peak in &self.peaks {
            self.peak(peak, stage, tones, pen);
        }
        self.ground(stage, tones, pen);
        for ember in &self.embers {
            let ink = if ember.age < 0.5 {
                light.light(0.55).mix(light, ember.age * 2.)
            } else {
                light.mix(warm, ember.age * 2. - 1.)
            };
            let seen = unit(1. - ember.age.powi(3));
            pen.dot(ember.at[0], ember.at[1], ember.size * (1. - 0.35 * ember.age), ink.clear(seen));
        }
    }
}
