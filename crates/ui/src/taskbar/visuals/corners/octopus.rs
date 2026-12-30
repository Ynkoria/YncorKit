use super::tools::{QUARTER, on};
use super::{Figure, Spot};
use crate::taskbar::visuals::kit::{mix, near, unit};
use crate::taskbar::visuals::random::Random;
use crate::taskbar::visuals::shape::Shape;
use crate::taskbar::visuals::{Pen, Tones, WHITE};
use yncorkit_audio::Sound;

const ARMS: usize = 5;
const JOINTS: usize = 18;
const EYES: u32 = 1;
const BUBBLES: u32 = 2;
const MOST_BUBBLES: usize = 24;
const BLINK: f32 = -0.14;

#[derive(Debug)]
pub struct Octopus {
    time: Option<f32>,
    stretch: [f32; ARMS],
    blink: f32,
    random: Random,
    bubbles: Vec<Bubble>,
}

#[derive(Debug)]
struct Bubble {
    way: f32,
    far: f32,
    speed: f32,
    size: f32,
    left: f32,
}

#[derive(Default)]
struct Arm {
    upper: Vec<[f32; 2]>,
    lower: Vec<[f32; 2]>,
    cups: Vec<([f32; 2], f32, f32)>,
}

impl Default for Octopus {
    fn default() -> Self {
        Self { time: None, stretch: [0.25; ARMS], blink: 2., random: Random::new(9), bubbles: Vec::new() }
    }
}

impl Octopus {
    fn arm(&self, arm: usize, curl: f32) -> Arm {
        let (stretch, time) = (self.stretch[arm], self.time.unwrap_or_default());
        let mut angle = 0.1 + (QUARTER - 0.2) * arm as f32 / 4.;
        let [mut x, mut y] = on(20., angle);
        let mut made = Arm::default();
        for joint in 0..=JOINTS {
            let part = joint as f32 / JOINTS as f32;
            let half = 14. * (1. - part).powf(0.75) + 1.5;
            let side = [-angle.sin(), angle.cos()];
            made.upper.push([x + side[0] * half, y + side[1] * half]);
            made.lower.push([x - side[0] * half, y - side[1] * half]);
            if (2..15).contains(&joint) {
                let away = half * 0.42 * curl;
                made.cups.push(([x - side[0] * away, y - side[1] * away], half * 0.36, part));
            }
            let sway = (time * 1.25 + arm as f32 * 1.9 - joint as f32 * 0.36).sin();
            angle += sway * (0.07 + 0.1 * stretch) + curl * (1. - stretch) * 0.5 * part.powf(1.5);
            let [across, down] = on(8.6 + 5.2 * stretch, angle);
            (x, y) = (x + across, y + down);
        }
        made
    }

    fn paint_arm(&self, arm: usize, sound: &Sound, spot: &Spot, tones: &Tones, pen: &mut Pen) {
        let curl = if (arm + spot.nook as usize).is_multiple_of(2) { 1. } else { -1. };
        let Arm { upper, lower, cups } = self.arm(arm, curl);
        let ink = tones.at(0.3 + ((arm * 2) % 5) as f32 / 5. * 0.65);
        let limb = |upper: &[[f32; 2]], lower: &[[f32; 2]]| {
            let back: Vec<_> = lower.iter().rev().copied().collect();
            let mut shape = Shape::default();
            shape.smooth(upper).smooth(&back).close();
            shape
        };
        pen.fill(&limb(&upper, &lower), ink.dark(0.42));
        let toward = |from: &[[f32; 2]], to: &[[f32; 2]]| -> Vec<[f32; 2]> {
            let pairs = from.iter().zip(to);
            pairs.map(|(from, to)| [0, 1].map(|side| mix(from[side], to[side], 0.24))).collect()
        };
        let face = if curl > 0. { limb(&upper, &toward(&lower, &upper)) } else { limb(&toward(&upper, &lower), &lower) };
        pen.fill(&face, ink);
        for ([x, y], radius, part) in cups {
            let level = sound.band(0.05 + arm as f32 * 0.17 + part * 0.12);
            pen.dot(x, y, radius * (0.8 + 0.5 * level), tones.0[0].light(0.15 + 0.5 * level).clear(0.55 + 0.45 * level));
            pen.dot(x, y, radius * 0.4, ink.dark(0.35));
        }
    }

    fn paint_eyes(&self, sound: &Sound, tones: &Tones, pen: &mut Pen) {
        let time = self.time.unwrap_or_default();
        let open = if self.blink < 0. { 0.12 } else { 1. };
        for way in [0.42, QUARTER - 0.42] {
            pen.moved(on(46. + sound.bass * 5., way), QUARTER / 2., [open, 1.], |pen| {
                pen.oval([0., 0.], [11.5, 11.5], 0., WHITE);
                let look = [3. + (time * 0.6).sin() * 1.5, (time * 0.45).cos() * 3.];
                pen.oval(look, [6.4, 6.4], 0., tones.0[2].dark(0.85));
                pen.oval([4.5, -2.4], [2., 2.], 0., WHITE);
            });
        }
    }
}

impl Figure for Octopus {
    fn step(&mut self, sound: &Sound, spot: &Spot) {
        let passed = spot.passed;
        let time = self.time.get_or_insert(spot.place() * 1.7);
        *time += passed * (0.7 + sound.power * 1.7);
        self.blink -= passed;
        if self.blink < BLINK {
            self.blink = 2. + (*time * 7.) % 3.;
        }
        for (arm, stretch) in self.stretch.iter_mut().enumerate() {
            let heard = sound.band(0.05 + arm as f32 * 0.17) + sound.band(0.13 + arm as f32 * 0.17);
            *stretch = near(*stretch, unit(0.12 + heard * 0.62), passed, spot.choose(0.42, 0.9));
        }
        if sound.hit > 0. && spot.variant == BUBBLES {
            for _ in 0..3 {
                self.bubbles.push(Bubble {
                    way: self.random.next() * QUARTER,
                    far: 52.,
                    speed: 50. + 60. * self.random.next(),
                    size: 3. + 6. * self.random.next(),
                    left: 1.,
                });
            }
        }
        for bubble in &mut self.bubbles {
            bubble.far += bubble.speed * passed;
            bubble.left -= passed * 0.55;
        }
        self.bubbles.retain(|bubble| bubble.left > 0.);
        let extra = self.bubbles.len().saturating_sub(MOST_BUBBLES);
        self.bubbles.drain(..extra);
    }

    fn paint(&self, sound: &Sound, spot: &Spot, tones: &Tones, pen: &mut Pen) {
        for arm in 0..ARMS {
            self.paint_arm(arm, sound, spot, tones, pen);
        }
        for bubble in &self.bubbles {
            let ([x, y], ink) = (on(bubble.far, bubble.way), tones.0[0].clear(bubble.left));
            pen.ring([x, y, bubble.size], 1.5, ink);
            pen.dot(x - bubble.size * 0.3, y - bubble.size * 0.3, bubble.size * 0.24, ink);
        }
        let has_eyes = spot.variant == EYES;
        let head = if has_eyes { 70. + sound.bass * 6. } else { 42. + sound.bass * 5. };
        pen.dot(0., 0., head + 4., tones.0[2].dark(0.42));
        pen.dot(-3., -3., head, tones.0[2].dark(0.08));
        if has_eyes {
            self.paint_eyes(sound, tones, pen);
        }
    }
}
