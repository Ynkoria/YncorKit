use super::random::Random;
use super::{Pen, Stage, Tones, Visual};
use yncorkit_audio::Sound;

const STEP: f32 = 4.;
const MOST_POINTS: usize = 240;
const MOST_DROPS: usize = 14;
const PULL: f32 = 420.;
const SPREAD: f32 = 1100.;
const RETURN: f32 = 45.;
const LONGEST_STEP: f32 = 1. / 240.;

#[derive(Default)]
pub struct Water {
    heights: Vec<f32>,
    speeds: Vec<f32>,
    drops: Vec<Drop>,
    random: Random,
}

struct Drop {
    place: f32,
    y: f32,
    speed: f32,
    weight: f32,
}

impl Water {
    fn rain(&mut self, sound: &Sound, stage: &Stage) {
        if sound.hit > 0. && stage.variant != 2 {
            let (count, weight) = if stage.variant == 1 { (3, 0.6) } else { (1, 1.) };
            for turn in 0..count {
                let place = 0.08 + 0.84 * self.random.next();
                self.drops.push(Drop { place, y: -3. - turn as f32 * 9., speed: 30., weight: sound.hit * weight });
            }
            self.drops.truncate(MOST_DROPS);
        }
        let last = self.heights.len() - 1;
        self.drops.retain_mut(|drop| {
            drop.speed += PULL * stage.passed;
            drop.y += drop.speed * stage.passed;
            let at = (drop.place * last as f32) as usize;
            let is_falling = drop.y <= stage.height * 0.5 + self.heights[at];
            if !is_falling {
                for away in -3_i32..=3 {
                    if let Some(speed) = at.checked_add_signed(away as isize).and_then(|at| self.speeds.get_mut(at)) {
                        *speed += 520. * drop.weight * (away as f32 * 0.45).cos();
                    }
                }
            }
            is_falling
        });
    }

    fn move_surface(&mut self, passed: f32, most: f32) {
        let last = self.heights.len() - 1;
        for at in 0..=last {
            let (before, after) = (self.heights[at.saturating_sub(1)], self.heights[(at + 1).min(last)]);
            let height = self.heights[at];
            let force = (before + after - 2. * height) * SPREAD - height * RETURN;
            self.speeds[at] = (self.speeds[at] + force * passed) * (1. - 1.1 * passed);
        }
        for (height, speed) in self.heights.iter_mut().zip(&self.speeds) {
            *height = (*height + speed * passed).clamp(-most, most);
        }
    }
}

impl Visual for Water {
    fn step(&mut self, sound: &Sound, stage: &Stage) {
        let count = ((stage.width / STEP) as usize).clamp(24, MOST_POINTS);
        self.heights.resize(count, 0.);
        self.speeds.resize(count, 0.);
        self.rain(sound, stage);
        if stage.variant == 2 {
            for (at, speed) in self.speeds.iter_mut().enumerate() {
                *speed += stage.passed * 520. * sound.bass * (at as f32 * 0.09 + sound.time * 1.6).sin();
            }
        }
        let turns = (stage.passed / LONGEST_STEP).ceil().clamp(1., 32.);
        for _ in 0..turns as usize {
            self.move_surface(stage.passed / turns, stage.height * 0.36);
        }
        let middle = self.heights.iter().sum::<f32>() / count as f32;
        self.heights.iter_mut().for_each(|height| *height -= middle);
    }

    fn paint(&self, sound: &Sound, stage: &Stage, tones: &Tones, pen: &mut Pen) {
        let (width, height) = (stage.width, stage.height);
        let level = height * 0.52 - sound.bass * 4.;
        let last = (self.heights.len().max(2) - 1) as f32;
        let surface: Vec<_> = self
            .heights
            .iter()
            .enumerate()
            .map(|(at, y)| {
                let ripple = (at as f32 * 1.1 + sound.time * 7.).sin() * sound.treble * 2.4;
                [at as f32 / last * width, level + y + ripple]
            })
            .collect();
        let back: Vec<_> = surface.iter().map(|[x, y]| [*x, level + (level - y) * 0.5 - 3.5]).collect();
        let Tones([light, middle, deep]) = *tones;
        pen.hill(&back, height, deep.clear(0.4), deep.clear(0.4));
        pen.hill(&surface, height, middle.clear(0.92), deep.toward(0x0a0a1e, 0.45).clear(0.9));
        pen.curve(&surface, 1.5, light, light);
        for drop in &self.drops {
            pen.rect([drop.place * width - 1.9, drop.y - 3.4, 3.8, 6.8], 1.9, light);
        }
    }
}
