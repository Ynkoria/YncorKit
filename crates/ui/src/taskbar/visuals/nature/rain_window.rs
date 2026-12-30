use super::flow::{Flow, Layout, NIGHT, ease};
use crate::taskbar::visuals::kit::unit;
use crate::taskbar::visuals::random::Random;
use crate::taskbar::visuals::shape::Shape;
use crate::taskbar::visuals::{Ink, Paint, Pen, Stage, Tones, Visual, WHITE};
use std::f32::consts::PI;
use yncorkit_audio::Sound;

const DOWNPOUR: usize = 1;
const APART: f32 = 21.;
const GONE: f32 = 9.;
const FULLNESS: [f32; 3] = [0.34, 0.4, 0.2];
const FALLING: [f32; 3] = [13., 22., 5.];
const WAITS: [f32; 3] = [0.1, 0.06, 0.2];
const ON_HIT: [usize; 3] = [2, 1, 0];

#[derive(Default)]
pub struct RainWindow {
    flow: Flow,
    layout: Layout,
    random: Random,
    lamps: Vec<Lamp>,
    beads: Vec<Bead>,
    falling: Vec<Falling>,
    most: usize,
    wait: f32,
    mist: f32,
}

struct Lamp {
    x: f32,
    y: f32,
    radius: f32,
    part: f32,
    tone: f32,
    level: f32,
}

struct Bead {
    x: f32,
    y: f32,
    size: f32,
    most: f32,
    is_trace: bool,
}

struct Falling {
    x: f32,
    y: f32,
    size: f32,
    speed: f32,
    turn: f32,
    trail: f32,
}

impl RainWindow {
    fn lay_out(&mut self, stage: &Stage) {
        let random = &mut self.random;
        let count = stage.count(APART, 1);
        let lamp = |place: usize| Lamp {
            x: (place as f32 + 0.2 + random.next() * 0.7) * APART,
            y: stage.height * (0.25 + 0.5 * random.next()),
            radius: 7. + random.next() * 6.,
            part: (place * 7 % count) as f32 / count as f32,
            tone: random.next(),
            level: 0.,
        };
        self.lamps = (0..count).map(lamp).collect();
        self.falling.clear();
        self.most = (stage.width * FULLNESS[stage.variant as usize % 3]).min(260.) as usize;
        let bead = |_| {
            let size = 1. + 2.7 * random.next().powf(1.9);
            let (x, y) = (random.next() * stage.width, random.next() * stage.height);
            Bead { x, y, size, most: size, is_trace: false }
        };
        self.beads = (0..self.most * 4 / 5).map(bead).collect();
    }

    fn let_fall(&mut self, passed: f32, sound: &Sound, stage: &Stage) {
        let variant = stage.variant as usize % 3;
        self.wait -= passed;
        let most = (stage.width / 300.).ceil() * FALLING[variant];
        let is_due = sound.hit > 0. || variant == DOWNPOUR && sound.power > 0.12;
        if !is_due || self.wait >= 0. || self.falling.len() as f32 >= most {
            return;
        }
        self.wait = WAITS[variant];
        let each = if variant == DOWNPOUR { 2 } else { 1 };
        let extra = if sound.hit > 0. { ON_HIT[variant] } else { 0 };
        for _ in 0..(stage.width / 400.).ceil() as usize * each + extra {
            let random = &mut self.random;
            self.falling.push(Falling {
                x: random.next() * stage.width,
                y: -4.,
                size: 2.9 + random.next() * 1.4,
                speed: 20.,
                turn: random.next() * 9.,
                trail: 0.,
            });
        }
    }

    fn slide(&mut self, passed: f32, sound: &Sound, stage: &Stage) {
        for drop in &mut self.falling {
            let pause = if (drop.y * 0.33 + drop.turn).sin() > 0.72 { 0.25 } else { 1. };
            let wanted = (55. + drop.size * 22.) * pause * (0.7 + sound.power);
            drop.speed += (wanted - drop.speed) * (1. - (-passed * 9.).exp());
            drop.y += drop.speed * passed;
            drop.x += (drop.y * 0.21 + drop.turn).sin() * passed * 9.;
            drop.trail -= drop.speed * passed;
            if drop.trail < 0. {
                drop.trail = 8. + self.random.next() * 13.;
                let x = drop.x + (self.random.next() - 0.5) * 1.6;
                let size = 0.8 + self.random.next() * 0.8;
                self.beads.push(Bead { x, y: drop.y - drop.size * 2.4, size, most: size, is_trace: true });
            }
            self.beads.retain(|bead| {
                let across = drop.size + bead.size * 0.6;
                (bead.x - drop.x).abs() >= across || (bead.y - drop.y).abs() >= drop.size
            });
        }
        self.falling.retain(|drop| drop.y < stage.height + 8.);
    }

    fn mist_up(&mut self, passed: f32, stage: &Stage) {
        self.mist += passed * stage.width * 0.075;
        while self.mist > 1. {
            self.mist -= 1.;
            if self.beads.len() < self.most {
                let random = &mut self.random;
                let (x, y) = (random.next() * stage.width, random.next() * stage.height);
                let most = 1.1 + 2.6 * random.next().powf(1.8);
                self.beads.push(Bead { x, y, size: 0.5, most, is_trace: false });
            }
        }
        for bead in &mut self.beads {
            if bead.is_trace {
                bead.size -= passed * 0.28;
                if bead.size < 0.4 {
                    bead.size = GONE;
                }
            } else if bead.size < bead.most {
                bead.size += passed * 1.6;
            }
        }
        self.beads.retain(|bead| bead.size < GONE);
        let extra = self.beads.len().saturating_sub(self.most);
        self.beads.drain(..extra);
    }

    fn inks(&self, x: f32, tones: &Tones) -> [Ink; 2] {
        let last = self.lamps.len().saturating_sub(1);
        let place = ((x / APART).max(0.) as usize).min(last);
        let (tone, level) = self.lamps.get(place).map_or((0., 0.), |lamp| (lamp.tone, lamp.level));
        let ink = tones.at(tone).light(0.3);
        [ink.toward(NIGHT, 0.78).clear(0.9), ink.clear(0.42 + 0.58 * unit(level * 1.3))]
    }
}

impl Visual for RainWindow {
    fn step(&mut self, sound: &Sound, stage: &Stage) {
        if self.layout.changed(stage) {
            self.lay_out(stage);
        }
        let passed = self.flow.step(sound, stage, 1.);
        for lamp in &mut self.lamps {
            lamp.level = ease(lamp.level, sound.band(lamp.part), stage, [0.05, 0.4]);
        }
        self.let_fall(passed, sound, stage);
        self.slide(passed, sound, stage);
        self.mist_up(passed, stage);
    }

    fn paint(&self, _: &Sound, _: &Stage, tones: &Tones, pen: &mut Pen) {
        for Lamp { x, y, radius, tone, level, .. } in &self.lamps {
            let (ink, wide) = (tones.at(*tone), radius * (0.85 + 0.3 * level));
            let (top, bottom) = (ink.light(0.2).clear(0.1 + 0.75 * level), ink.clear(0.05 + 0.28 * level));
            pen.dot(*x, *y, wide, Paint::down(y - radius, y + radius, top, bottom));
            pen.ring([*x, *y, wide - 0.6], 1.2, ink.light(0.3).clear(0.07 + 0.45 * level));
        }
        for Bead { x, y, size, .. } in &self.beads {
            let [top, bottom] = self.inks(*x, tones);
            if *size > 1.3 {
                let (wide, tall) = (size * 0.92, size * 1.08);
                pen.fading([x - wide, y - tall, wide * 2., tall * 2.], wide, top, bottom);
            } else {
                pen.dot(*x, *y, *size, bottom);
            }
        }
        for Falling { x, y, size, speed, .. } in &self.falling {
            let [top, bottom] = self.inks(*x, tones);
            let (x, y, size, tail) = (*x, *y, *size, (speed * 0.16).min(20.));
            let wet = tones.0[0];
            pen.fading([x - size * 0.45, y - tail, size * 0.9, tail], 0., wet.clear(0.), wet.clear(0.22));
            let (tip, side) = ([x, y - size * 2.3], y + size * 0.15);
            let mut shape = Shape::default();
            shape
                .go(tip[0], tip[1])
                .curve([x + size * 0.5, y - size], [x + size, y - size * 0.5], [x + size, side])
                .arc([x, side], [size, size], 0., [0., PI])
                .curve([x - size, y - size * 0.5], [x - size * 0.5, y - size], tip)
                .close();
            pen.fill(&shape, Paint::down(y - size * 2., y + size, top, bottom));
            pen.dot(x - size * 0.32, y - size * 0.35, size * 0.24, WHITE.clear(0.85));
        }
    }
}
