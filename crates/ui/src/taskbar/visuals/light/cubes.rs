use crate::taskbar::visuals::kit::{near, unit};
use crate::taskbar::visuals::{BLACK, Paint, Pen, Stage, Tones, Visual};
use yncorkit_audio::Sound;

const HALF: f32 = 10.4;
const ROWS: usize = 4;
const STARTS: [f32; ROWS] = [0.1, 0.02, 0.06, 0.];
const FROM_LEFT: u32 = 1;
const CHECKED: u32 = 2;

#[derive(Default)]
pub struct Cubes {
    levels: Vec<f32>,
}

fn across(row: usize, column: usize) -> f32 {
    (column as f32 + if row % 2 == 1 { 0.5 } else { 0. } - 0.5) * HALF * 2.
}

fn place_of(x: f32, stage: &Stage) -> f32 {
    let part = x / stage.width;
    unit(if stage.variant == FROM_LEFT { part } else { (part - 0.5).abs() * 2. })
}

impl Visual for Cubes {
    fn step(&mut self, sound: &Sound, stage: &Stage) {
        let columns = (stage.width / (HALF * 2.)).ceil() as usize + 2;
        self.levels.resize(columns * ROWS, 0.);
        for (cube, level) in self.levels.iter_mut().enumerate() {
            let (row, column) = (cube / columns, cube % columns);
            let wanted = sound.band(unit(place_of(across(row, column), stage) * 0.8 + STARTS[row]));
            let is_low = stage.variant == CHECKED && (column + row) % 2 == 1;
            let time = stage.choose(0.12 + row as f32 * 0.02, 0.5);
            *level = near(*level, if is_low { wanted * 0.15 } else { wanted }, stage.passed, time);
        }
    }

    fn paint(&self, _: &Sound, stage: &Stage, tones: &Tones, pen: &mut Pen) {
        let (columns, low) = (self.levels.len() / ROWS, HALF * 0.5);
        for (cube, level) in self.levels.iter().enumerate() {
            let (row, level) = (cube / columns, unit(*level));
            let x = across(row, cube % columns);
            let y = stage.height * 0.52 + row as f32 * low - level * stage.height * 0.43;
            let ink = tones.at(place_of(x, stage));
            let night = BLACK.dark(1.);
            let (floor, light) = (stage.height + 2., 0.25 + 0.75 * level);
            let side = |first: f32, last: f32| {
                Paint::down(y, floor.min(y + 30.), night.mix(ink, first), night.mix(ink, last))
            };
            let left = [[x - HALF, y], [x, y + low], [x, floor], [x - HALF, floor]];
            pen.shape(&left, side(0.18 + 0.42 * light, 0.1));
            let right = [[x, y + low], [x + HALF, y], [x + HALF, floor], [x, floor]];
            pen.shape(&right, side(0.3 + 0.5 * light, 0.18));
            let top = [[x, y - low], [x + HALF, y], [x, y + low], [x - HALF, y]];
            pen.shape(&top, night.mix(ink, 0.55 + 0.45 * light).light(0.32 * level));
        }
    }
}
