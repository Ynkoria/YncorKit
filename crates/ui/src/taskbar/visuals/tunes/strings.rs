use crate::taskbar::visuals::kit::{near, part_of};
use crate::taskbar::visuals::shape::Shape;
use crate::taskbar::visuals::{Ink, Pen, Stage, Tones, Visual};
use std::f32::consts::{PI, TAU};
use yncorkit_audio::Sound;

const BASS: u32 = 1;
const BOWED: u32 = 2;
const STEPS: usize = 30;

pub struct Strings {
    strings: Vec<Line>,
    bow: f32,
    is_back: bool,
}

#[derive(Clone, Default)]
struct Line {
    swing: f32,
    level: f32,
    turn: f32,
}

impl Default for Strings {
    fn default() -> Self {
        Self { strings: Vec::new(), bow: 0.5, is_back: false }
    }
}

fn board(stage: &Stage, tones: &Tones, pen: &mut Pen) {
    let (width, height) = (stage.width, stage.height);
    let frets = ((width / 42.) as usize).max(5);
    let each = width / frets as f32;
    pen.rect([0., 3., width, height - 6.], 3., tones.0[2].dark(0.82).clear(0.9));
    for fret in 1..frets {
        pen.rect([fret as f32 * each - 0.75, 3., 1.5, height - 6.], 0., tones.0[1].clear(0.3));
    }
    for fret in (2..frets).step_by(2) {
        pen.dot((fret as f32 + 0.5) * each, height / 2., 3., tones.0[0].clear(0.22));
    }
}

fn stroke(points: [[f32; 2]; 2], width: f32, ink: Ink, pen: &mut Pen) {
    pen.trace_round(&Shape::line_of(&points), width, ink);
}

impl Visual for Strings {
    fn step(&mut self, sound: &Sound, stage: &Stage) {
        let count = if stage.variant == BASS { 4 } else { 6 };
        self.strings.resize(count, Line::default());
        for (place, line) in self.strings.iter_mut().enumerate() {
            let level = sound.band((place as f32 + 0.4) / count as f32 * 0.8);
            if level > line.level + 0.1 {
                line.swing = line.swing.max(level);
            }
            line.level = near(line.level, level, stage.passed, 0.12);
            line.swing = (level * 0.45).max(line.swing * (-stage.passed / 0.55).exp());
            let pace = (7.4 + place as f32 * 0.7) * stage.choose(1., 0.5);
            line.turn = (line.turn + stage.passed * pace) % TAU;
        }
        let way = stage.passed * 0.35 * (0.2 + sound.middle);
        self.bow += if self.is_back { -way } else { way };
        self.is_back = if self.is_back { self.bow > 0.1 } else { self.bow > 0.9 };
    }

    fn paint(&self, _: &Sound, stage: &Stage, tones: &Tones, pen: &mut Pen) {
        board(stage, tones, pen);
        let (width, height, count) = (stage.width, stage.height, self.strings.len());
        let room = height / (count as f32 + 0.5);
        for (place, line) in self.strings.iter().enumerate() {
            let y = room * (place as f32 + 0.75);
            let swing = line.swing * room * 0.62;
            let waves = 2. + (place % 3) as f32;
            let ink = tones.at(part_of(place, count));
            let haze = |step: usize, side: f32| {
                let part = step as f32 / STEPS as f32;
                [part * width, y + side * (part * PI * waves).sin().abs() * swing]
            };
            let points = (0..=STEPS).map(|step| haze(step, 1.));
            let points = points.chain((0..=STEPS).rev().map(|step| haze(step, -1.)));
            pen.shape(&points.collect::<Vec<_>>(), ink.clear(0.2));
            let steps = (width / 8.).ceil() as usize;
            let points = (0..=steps).map(|step| {
                let part = step as f32 / steps as f32;
                let shape = (part * PI * waves).sin() * (part * PI).sin().max(0.).powf(0.3);
                [part * width, y + shape * line.turn.sin() * swing]
            });
            let (thick, thinner) = if stage.variant == BASS { (2.6, 0.35) } else { (2., 0.18) };
            let mut shape = Shape::default();
            shape.smooth(&points.collect::<Vec<_>>());
            pen.trace_round(&shape, thick - place as f32 * thinner, ink.clear(0.85));
        }
        if stage.variant == BOWED {
            let x = self.bow * width;
            stroke([[x - 10., 2.], [x + 10., height - 2.]], 2.2, tones.0[0], pen);
            stroke([[x - 14., 2.], [x + 6., height - 2.]], 1.2, tones.0[1].clear(0.7), pen);
        }
    }
}
