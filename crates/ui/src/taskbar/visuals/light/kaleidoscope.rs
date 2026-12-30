use crate::taskbar::visuals::kit::{near, unit};
use crate::taskbar::visuals::shape::Shape;
use crate::taskbar::visuals::{Pen, Stage, Tones, Visual};
use std::f32::consts::TAU;
use yncorkit_audio::Sound;

const ROWS: [i32; 3] = [2, 1, 3];
const LARGE: u32 = 1;

pub struct Kaleidoscope {
    turn: f32,
    levels: [f32; 3],
}

impl Default for Kaleidoscope {
    fn default() -> Self {
        Self { turn: 1., levels: [0.; 3] }
    }
}

type Mirror = [[f32; 2]; 3];

fn mirrors(width: f32, height: f32, rows: i32) -> Vec<Mirror> {
    let tall = height / rows as f32;
    let wide = tall * 1.1547;
    let mut found = Vec::new();
    for row in 0..rows {
        for column in -1 - row / 2..=(width / wide) as i32 + 1 {
            let corner = |[across, down]: [i32; 2]| {
                let spot = [(across as f32 + down as f32 / 2.) * wide, down as f32 * tall];
                (spot, (across - down).rem_euclid(3) as usize)
            };
            let (next, below) = (column + 1, row + 1);
            let pair = [[[column, row], [next, row], [column, below]], [[next, row], [next, below], [column, below]]];
            for corners in pair {
                let mut mirror = Mirror::default();
                for (spot, at) in corners.map(corner) {
                    mirror[at] = spot;
                }
                if mirror.iter().any(|spot| spot[0] > 0.) && mirror.iter().any(|spot| spot[0] < width) {
                    found.push(mirror);
                }
            }
        }
    }
    found
}

fn mirrored(mirrors: &[Mirror], piece: &[[f32; 2]]) -> Shape {
    let mut shape = Shape::default();
    for [first, second, third] in mirrors {
        let points = piece.iter().map(|[u, v]| {
            [0, 1].map(|side| first[side] * u + second[side] * v + third[side] * (1. - u - v))
        });
        let mut points: Vec<_> = points.collect();
        let turn = (second[0] - first[0]) * (third[1] - first[1]) - (second[1] - first[1]) * (third[0] - first[0]);
        if turn < 0. {
            points.reverse();
        }
        shape.points(&points).close();
    }
    shape
}

impl Visual for Kaleidoscope {
    fn step(&mut self, sound: &Sound, stage: &Stage) {
        self.turn += stage.pace() * sound.power * 1.9;
        let wanted = [sound.bass * 1.15, sound.middle * 1.25, sound.treble * 1.35];
        for (level, wanted) in self.levels.iter_mut().zip(wanted) {
            *level = near(*level, unit(wanted), stage.passed, stage.choose(0.22, 0.5));
        }
    }

    fn paint(&self, _: &Sound, stage: &Stage, tones: &Tones, pen: &mut Pen) {
        let mirrors = mirrors(stage.width, stage.height, ROWS[stage.variant as usize % ROWS.len()]);
        if stage.variant == LARGE {
            pen.rect([0., 0., stage.width, stage.height], 0., tones.0[2].dark(0.66));
        }
        let ([bass, middle, treble], turn) = (self.levels, self.turn);
        let wave = |pace: f32, start: f32| 0.5 + 0.5 * (turn * pace + start).sin();
        let (first, last) = (0.2 + 0.46 * bass, 0.2 + 0.46 * bass * wave(0.6, 1.));
        let piece = [[1., 0.], [1. - first, first], [0.62 - 0.3 * bass, 0.19 + 0.15 * bass], [1. - last, 0.]];
        pen.fill(&mirrored(&mirrors, &piece), tones.0[2].dark(0.12));
        let (first, last) = (0.18 + 0.44 * middle, 0.18 + 0.44 * middle * wave(0.8, 2.));
        let piece = [[0., 1.], [first, 1. - first], [0.17 + 0.1 * middle, 0.66 - 0.24 * middle], [0., 1. - last]];
        pen.fill(&mirrored(&mirrors, &piece), tones.0[1]);
        let (first, last) = (0.16 + 0.42 * treble, 0.16 + 0.42 * treble * wave(1., 4.));
        let piece = [[0., 0.], [first, 0.], [0.16 + 0.12 * treble; 2], [0., last]];
        pen.fill(&mirrored(&mirrors, &piece), tones.0[0].mix(tones.0[1], 0.25));
        let reach = 0.07 + 0.09 * (bass + middle + treble);
        let corner = |place: usize| {
            let angle = turn * 0.8 + place as f32 * TAU / 3.;
            [1. / 3. + reach * angle.cos(), 1. / 3. + reach * (angle + TAU / 3.).cos()]
        };
        pen.fill(&mirrored(&mirrors, &[corner(0), corner(1), corner(2)]), tones.0[0].light(0.35).clear(0.92));
    }
}
