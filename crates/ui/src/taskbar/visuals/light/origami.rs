use crate::taskbar::visuals::kit::{near, part_of, unit, wide};
use crate::taskbar::visuals::shape::Shape;
use crate::taskbar::visuals::{Ink, Pen, Stage, Tones, Visual};
use std::f32::consts::FRAC_PI_2;
use yncorkit_audio::Sound;

const SIZES: [f32; 3] = [50., 39., 50.];
const SPEEDS: [f32; 3] = [8., 4.2, 5.];
const PINWHEEL: u32 = 1;
const BOAT: u32 = 2;

#[derive(Default)]
pub struct Origami {
    papers: Vec<Paper>,
}

struct Paper {
    turn: f32,
    level: f32,
}

fn crane([x, y]: [f32; 2], size: f32, flap: f32, ink: Ink, pen: &mut Pen) {
    let (wing, shift) = (-0.98 * flap, 0.16 * (1. - flap.abs()));
    let mut face = |ink: Ink, points: &[[f32; 2]]| {
        pen.shape(&points.iter().map(|[across, down]| [x + across * size, y + down * size]).collect::<Vec<_>>(), ink);
    };
    let (low, middle, high) = (ink.dark(0.5), ink.dark(0.24), ink.light(0.38));
    face(low, &[[-0.2, 0.1], [0.3, 0.06], [0.42 + shift, wing * 0.92]]);
    face(middle, &[[0.02, 0.3], [0.92, -0.42], [0.2, 0.02]]);
    face(middle, &[[0.02, 0.34], [-0.66, -0.56], [-0.3, 0.04]]);
    face(high, &[[-0.68, -0.6], [-1., -0.28], [-0.52, -0.34]]);
    face(ink, &[[-0.34, 0.08], [0., 0.42], [0.34, 0.08], [0., -0.02]]);
    face(low, &[[0., 0.42], [0.34, 0.08], [0.02, 0.1]]);
    face(high, &[[-0.34, 0.08], [0.02, 0.16], [-0.14 + shift, wing]]);
    face(ink.light(0.12), &[[0.02, 0.16], [0.34, 0.08], [-0.14 + shift, wing]]);
}

fn pinwheel(at: [f32; 2], radius: f32, turn: f32, ink: Ink, pen: &mut Pen) {
    for side in 0..4 {
        let start = turn + side as f32 * FRAC_PI_2;
        let spot = |part: f32, away: f32| {
            let (sin, cos) = (start + away).sin_cos();
            [at[0] + cos * radius * part, at[1] + sin * radius * part]
        };
        pen.shape(&[at, spot(1., 0.), spot(0.74, 0.78)], ink.dark(0.4));
        pen.shape(&[at, spot(0.74, 0.78), spot(0.5, 0.98)], ink.light(if side % 2 == 1 { 0.12 } else { 0.38 }));
    }
    pen.dot(at[0], at[1], radius * 0.13, ink.light(0.75));
}

fn boat(at: [f32; 2], size: f32, lean: f32, ink: Ink, pen: &mut Pen) {
    pen.moved(at, lean, [size, size], |pen| {
        pen.shape(&[[-0.42, 0.05], [0., -0.95], [0., 0.05]], ink.light(0.4));
        pen.shape(&[[0., 0.05], [0., -0.95], [0.42, 0.05]], ink.dark(0.28));
        pen.shape(&[[-1., -0.12], [0., 0.12], [-0.02, 0.62], [-0.6, 0.62]], ink);
        pen.shape(&[[1., -0.12], [0., 0.12], [-0.02, 0.62], [0.6, 0.62]], ink.dark(0.42));
    });
}

impl Visual for Origami {
    fn step(&mut self, sound: &Sound, stage: &Stage) {
        let kind = stage.variant as usize % SIZES.len();
        let count = stage.count(SIZES[kind], 2);
        if self.papers.len() != count {
            self.papers = (0..count).map(|place| Paper { turn: place as f32 * 1.9, level: 0. }).collect();
        }
        for (place, paper) in self.papers.iter_mut().enumerate() {
            let wanted = unit(wide(sound, (place as f32 + 0.3) / count as f32 * 0.92) * 1.1);
            paper.level = near(paper.level, wanted, stage.passed, stage.choose(0.13, 0.5));
            paper.turn += stage.pace() * paper.level * SPEEDS[kind];
        }
    }

    fn paint(&self, sound: &Sound, stage: &Stage, tones: &Tones, pen: &mut Pen) {
        let (width, height, count) = (stage.width, stage.height, self.papers.len());
        for (place, Paper { turn, level }) in self.papers.iter().enumerate() {
            let ink = tones.at(part_of(place, count));
            let x = (place as f32 + 0.5) * width / count as f32;
            match stage.variant {
                PINWHEEL => {
                    let y = height * 0.42;
                    pen.rect([x - 0.8, y, 1.6, height - y], 0., tones.0[0].clear(0.35));
                    pinwheel([x, y], height * 0.32 * (0.86 + 0.2 * level), *turn, ink, pen);
                }
                BOAT => {
                    let at = [x + (turn * 0.5).sin() * 2., height * 0.56 - level * 5. + turn.sin() * 3. * level];
                    boat(at, height * 0.37, (turn + 0.8).sin() * 0.3 * level, ink, pen);
                }
                _ => {
                    let y = height * 0.6 + if place % 2 == 1 { 2. } else { -1. } + turn.sin() * 3. * level;
                    let flap = 0.72 * (1. - level) + level * (0.18 + 0.82 * (turn + 1.2).sin());
                    crane([x, y], height * 0.53, flap, ink, pen);
                }
            }
        }
        if stage.variant == BOAT {
            let flow = self.papers.first().map_or(0., |paper| paper.turn * 0.6);
            let wave = |step: usize| {
                let x = step as f32 * 6. - 4.;
                [x, height * 0.84 + (x * 0.075 + flow).sin() * (1. + sound.bass * 2.4)]
            };
            let points: Vec<_> = (0..(width / 6.) as usize + 3).map(wave).collect();
            let water = tones.0[2].dark(0.35).clear(0.92);
            pen.hill(&points, height, water, water);
            let mut line = Shape::default();
            line.smooth(&points);
            pen.trace(&line, 1.1, tones.0[0].clear(0.7));
        }
    }
}
