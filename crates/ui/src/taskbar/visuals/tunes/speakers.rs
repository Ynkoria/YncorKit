use crate::taskbar::visuals::kit::near;
use crate::taskbar::visuals::{Ink, Pen, Stage, Tones, Visual};
use std::f32::consts::TAU;
use yncorkit_audio::Sound;

const LARGE: f32 = 21.;
const SMALL: f32 = 10.4;
const ALL_LARGE: u32 = 1;
const ALL_SMALL: u32 = 2;
const CONE: u32 = 0x161314;

#[derive(Default)]
pub struct Speakers {
    key: (f32, u32),
    speakers: Vec<Speaker>,
}

struct Speaker {
    at: [f32; 2],
    radius: f32,
    band: f32,
    level: f32,
    turn: f32,
    push: f32,
}

impl Speakers {
    fn build(&mut self, width: f32, variant: u32) {
        self.key = (width, variant);
        self.speakers.clear();
        let mut x = 2.;
        while x < width - 14. {
            let is_large = match variant {
                ALL_LARGE => true,
                ALL_SMALL => false,
                _ => self.speakers.len() % 3 != 1,
            };
            let radius = if is_large { LARGE } else { SMALL };
            if is_large && x + radius * 2. > width {
                break;
            }
            let rows: &[f32] = if is_large { &[24.] } else { &[12.6, 35.4] };
            let speaker =
                |y: &f32| Speaker { at: [x + radius, *y], radius, band: 0., level: 0., turn: 0., push: 0. };
            self.speakers.extend(rows.iter().map(speaker));
            x += radius * 2. + 4.;
        }
        let count = self.speakers.len() as f32;
        for (place, speaker) in self.speakers.iter_mut().enumerate() {
            let part = place as f32 / count;
            speaker.band = if speaker.radius == LARGE { 0.02 + 0.3 * part } else { 0.35 + 0.6 * part };
        }
    }
}

impl Visual for Speakers {
    fn step(&mut self, sound: &Sound, stage: &Stage) {
        if self.key != (stage.width, stage.variant) {
            self.build(stage.width, stage.variant);
        }
        for speaker in &mut self.speakers {
            speaker.level = near(speaker.level, sound.band(speaker.band), stage.passed, stage.choose(0.05, 0.25));
            let pace = if speaker.radius == LARGE { 34. } else { 52. } * stage.choose(1., 0.4);
            speaker.turn = (speaker.turn + stage.passed * pace) % TAU;
            speaker.push = speaker.level * (0.72 + 0.28 * speaker.turn.sin());
        }
    }

    fn paint(&self, _: &Sound, stage: &Stage, tones: &Tones, pen: &mut Pen) {
        for Speaker { at: [x, y], radius, push, .. } in &self.speakers {
            let (ink, is_large) = (tones.at(x / stage.width), *radius == LARGE);
            let case = [x - radius, y - radius, radius * 2., radius * 2.];
            pen.rect(case, if is_large { 6. } else { 4. }, ink.dark(0.72));
            pen.dot(*x, *y, radius * 0.9, ink.light(0.2).clear(0.55 + 0.45 * push));
            pen.dot(*x, *y, radius * 0.8, Ink::from(CONE));
            pen.dot(*x, *y, radius * (0.58 + 0.17 * push), ink.dark(0.55));
            pen.ring([*x, *y, radius * (0.44 + 0.17 * push)], 1.2, ink.clear(0.45));
            pen.dot(*x, *y, radius * (0.22 + 0.16 * push), ink.light(0.12).clear(0.55 + 0.45 * push));
            if is_large {
                for [across, down] in [[-1., -1.], [1., -1.], [-1., 1.], [1., 1.]] {
                    let away = radius * 0.82;
                    pen.dot(x + across * away, y + down * away, 1.2, ink.clear(0.6));
                }
            }
        }
    }
}
