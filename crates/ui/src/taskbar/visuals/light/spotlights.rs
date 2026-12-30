use crate::taskbar::visuals::kit::{near, part_of, unit, wide};
use crate::taskbar::visuals::random::Random;
use crate::taskbar::visuals::{Ink, Paint, Pen, Stage, Tones, Visual};
use yncorkit_audio::Sound;

const IRON: u32 = 0x4a4246;
const CROSSED: u32 = 2;

#[derive(Default)]
pub struct Spotlights {
    turn: f32,
    crowd: Vec<Guest>,
}

struct Guest {
    away: f32,
    tall: f32,
    taste: f32,
    jump: f32,
}

impl Spotlights {
    fn lamps(&self, sound: &Sound, stage: &Stage, tones: &Tones, pen: &mut Pen) {
        let (count, floor) = (stage.count(46., 3), stage.height - 5.);
        let each = stage.width / count as f32;
        for place in 0..count {
            let number = place as f32;
            let level = unit(wide(sound, (number + 0.3) / count as f32 * 0.92) * 1.15);
            let (x, ink) = ((number + 0.5) * each, tones.at(part_of(place, count)));
            let turn = if stage.variant == CROSSED {
                (if place % 2 == 1 { 1. } else { -1. }) * (0.55 + 0.3 * (self.turn * 0.8).sin())
            } else {
                (self.turn * (0.8 + 0.17 * (place % 3) as f32) + number * 1.9).sin() * 0.62
            };
            let (away, radius) = (turn * each * 1.15, 8. + level * 7.);
            let end = x + away;
            let long = away.hypot(floor);
            let side = [floor / long * 2.2, -away / long * 2.2];
            for (grown, strength) in [(1.5, 0.38), (0.85, 0.95)] {
                let points = [
                    [x - side[0], 4. - side[1]],
                    [x + side[0], 4. + side[1]],
                    [end + radius * grown, floor],
                    [end - radius * grown, floor],
                ];
                let first = ink.light(0.35).clear(strength * (0.12 + 0.88 * level));
                pen.shape(&points, Paint::down(4., floor, first, ink.clear(strength * level * 0.38)));
            }
            pen.oval([end, floor], [radius * 1.15, 2.6], 0., ink.light(0.3).clear(0.1 + 0.6 * level));
            pen.moved([x, 1.], -away.atan2(floor), [1., 1.], |pen| {
                pen.rect([-4., -2., 8., 6.5], 1.6, Ink::from(IRON));
                pen.rect([-3., 3.6, 6., 1.8], 0.9, ink.light(0.6).clear(0.3 + 0.7 * level));
            });
        }
        pen.rect([0., 0., stage.width, 1.4], 0., Ink::from(IRON));
    }
}

impl Visual for Spotlights {
    fn step(&mut self, sound: &Sound, stage: &Stage) {
        self.turn += stage.pace() * sound.power * 3.4;
        let count = stage.count(6.6, 4);
        if self.crowd.len() != count {
            let mut random = Random::new(17);
            let mut next = || random.next();
            let guest = |_| Guest { away: next(), tall: next(), taste: next(), jump: 0. };
            self.crowd = (0..count).map(guest).collect();
        }
        for guest in &mut self.crowd {
            let wanted = unit(sound.beat * 1.5 * (0.35 + guest.taste));
            guest.jump = near(guest.jump, wanted, stage.passed, stage.choose(0.05, 0.35));
        }
    }

    fn paint(&self, sound: &Sound, stage: &Stage, tones: &Tones, pen: &mut Pen) {
        self.lamps(sound, stage, tones, pen);
        if stage.variant != 0 {
            return;
        }
        let (ink, each) = (tones.0[2].dark(0.74), stage.width / self.crowd.len().max(1) as f32);
        for (place, guest) in self.crowd.iter().enumerate() {
            let x = (place as f32 + 0.25 + guest.away * 0.5) * each;
            let y = stage.height - 6. - guest.tall * 3.5 - guest.jump * 5.5;
            pen.dot(x, y, 2.7, ink);
            pen.rect([x - 3.6, y + 2.7, 7.2, 14.], 3., ink);
            if guest.taste > 0.55 {
                let side = if guest.taste > 0.78 { 1. } else { -1. };
                let lift = guest.jump * 4.;
                let arm = [[2., 5.], [5.4, -2. - lift], [3.6, -2.6 - lift], [0.6, 4.]];
                pen.shape(&arm.map(|[across, down]| [x + side * across, y + down]), ink);
            }
        }
    }
}
