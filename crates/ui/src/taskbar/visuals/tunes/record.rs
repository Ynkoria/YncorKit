use crate::taskbar::visuals::kit::mix;
use crate::taskbar::visuals::shape::Shape;
use crate::taskbar::visuals::{Ink, Pen, Stage, Tones, Visual, WHITE};
use std::collections::VecDeque;
use std::f32::consts::{PI, TAU};
use yncorkit_audio::Sound;

const TWO: u32 = 1;
const LARGE: u32 = 2;
const MOMENT: f32 = 0.033;
const MOST: usize = 640;
const VINYL: u32 = 0x0d0b0c;
const HOLE: u32 = 0x1b1819;

#[derive(Default)]
pub struct Record {
    turn: f32,
    since: f32,
    heard: VecDeque<f32>,
}

fn slice(x: f32, y: f32, radius: f32, from: f32, long: f32) -> Shape {
    let mut shape = Shape::default();
    shape.go(x, y).arc([x, y], [radius, radius], 0., [from, from + long]).close();
    shape
}

fn disk(sound: &Sound, tones: &Tones, [x, y, radius]: [f32; 3], turn: f32, pen: &mut Pen) {
    pen.dot(x, y, radius, Ink::from(VINYL));
    for groove in 0..5 {
        let groove = groove as f32;
        let ink = tones.at(groove / 4.).clear(0.16 + 0.6 * sound.band(0.1 + groove * 0.18));
        pen.ring([x, y, radius * (0.48 + groove * 0.115)], 1., ink);
    }
    for start in [-0.5, PI - 0.5] {
        pen.fill(&slice(x, y, radius * 0.97, start, 0.42), WHITE.clear(0.14));
    }
    pen.dot(x, y, radius * 0.38, tones.0[1]);
    pen.fill(&slice(x, y, radius * 0.38, turn, 1.7), tones.0[2]);
    let (sin, cos) = turn.sin_cos();
    pen.dot(x + cos * radius * 0.26, y + sin * radius * 0.26, radius * 0.07, tones.0[0]);
    pen.dot(x, y, 1.8, Ink::from(HOLE));
}

fn arm(tones: &Tones, [x, y, radius]: [f32; 3], side: f32, place: f32, pen: &mut Pen) {
    let foot = x + side * (radius + 9.);
    let reach = mix(0.93, 0.46, place) * radius;
    let (sin, cos) = 0.75_f32.sin_cos();
    let (tip_x, tip_y) = (x + side * cos * reach, y + sin * reach * 0.7);
    let way = Shape::line_of(&[[foot, 5.], [foot - side, 21.], [tip_x, tip_y]]);
    pen.trace_round(&way, 2., tones.0[0].light(0.4));
    pen.dot(foot, 6., 3.4, tones.0[0]);
    let head = [[-3., -2.], [3., -2.], [1.5, 4.], [-1.5, 4.]];
    pen.shape(&head.map(|[across, down]| [tip_x + across, tip_y + down]), tones.0[0]);
}

impl Record {
    fn groove(&self, from: f32, to: f32, height: f32, tones: &Tones, pen: &mut Pen) {
        if to - from < 20. {
            return;
        }
        let count = ((to - from) / 3.) as usize;
        for (side, ink) in [(1., tones.0[0]), (-1., tones.0[1])] {
            let points = (0..count).map(|step| {
                let level = self.heard.iter().rev().nth(step).copied().unwrap_or_default();
                let fall = 1. - step as f32 / count as f32 * 0.6;
                [from + step as f32 * 3., height / 2. + side * level * height * 0.42 * fall]
            });
            pen.trace(&Shape::line_of(&points.collect::<Vec<_>>()), 1.5, ink.clear(0.85));
        }
    }
}

impl Visual for Record {
    fn step(&mut self, sound: &Sound, stage: &Stage) {
        if sound.power > 0.02 {
            self.turn = (self.turn + stage.passed * stage.choose(3.5, 1.75)) % TAU;
        }
        self.since += stage.passed;
        while self.since > MOMENT {
            self.since -= MOMENT;
            self.heard.push_back(sound.loudness * (0.55 + 0.45 * (sound.time * 37.).sin()));
            if self.heard.len() > MOST {
                self.heard.pop_front();
            }
        }
    }

    fn paint(&self, sound: &Sound, stage: &Stage, tones: &Tones, pen: &mut Pen) {
        let (width, height, place) = (stage.width, stage.height, sound.place.unwrap_or(0.3));
        let radius = height * 0.46;
        let left = [radius + 3., height / 2., radius];
        match stage.variant {
            TWO => {
                let right = [width - radius - 3., height / 2., radius];
                disk(sound, tones, left, self.turn, pen);
                arm(tones, left, 1., place, pen);
                disk(sound, tones, right, -self.turn, pen);
                arm(tones, right, -1., place, pen);
                self.groove(2. * radius + 22., width - 2. * radius - 22., height, tones, pen);
            }
            LARGE => {
                let large = [height * 0.8, height * 1.12, height * 1.05];
                disk(sound, tones, large, self.turn, pen);
                self.groove(large[0] + large[2] + 6., width - 2., height, tones, pen);
            }
            _ => {
                disk(sound, tones, left, self.turn, pen);
                arm(tones, left, 1., place, pen);
                self.groove(left[0] + radius + 20., width - 2., height, tones, pen);
            }
        }
    }
}
