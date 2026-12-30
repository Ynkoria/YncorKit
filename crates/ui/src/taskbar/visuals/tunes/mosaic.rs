use crate::taskbar::visuals::kit::{mix, near, unit};
use crate::taskbar::visuals::random::Random;
use crate::taskbar::visuals::shape::Shape;
use crate::taskbar::visuals::{COVER_SIDE, Ink, Pen, Stage, Tones, Visual};
use std::f32::consts::{FRAC_PI_2, FRAC_PI_4, TAU};
use yncorkit_audio::Sound;

const STEP: f32 = 5.4;
const SIDE: f32 = 5.;
const LEFT: f32 = 4.;
const RIBBON: u32 = 1;
const TURNING: u32 = 2;

pub struct Mosaic {
    tiles: Vec<Tile>,
    columns: Vec<f32>,
    random: Random,
    due: f32,
}

struct Tile {
    reach: f32,
    lift: f32,
    phase: f32,
    flight: Option<f32>,
    shown: f32,
}

impl Default for Mosaic {
    fn default() -> Self {
        let mut random = Random::new(17);
        let mut next = || random.next();
        let tile = |_| Tile {
            reach: 0.35 + 0.65 * next(),
            lift: next() * 2. - 1.,
            phase: next() * TAU,
            flight: None,
            shown: 1.,
        };
        let tiles = (0..COVER_SIDE * COVER_SIDE).map(tile).collect();
        Self { tiles, columns: Vec::new(), random: Random::new(23), due: 0. }
    }
}

fn color(column: usize, row: usize, stage: &Stage, tones: &Tones) -> Ink {
    if let Some(cover) = stage.cover {
        return Ink::from(cover[row * COVER_SIDE + column]);
    }
    let (x, y) = ((column as f32 - 3.5) / 4., (row as f32 - 3.) / 4.);
    if row > 5 {
        tones.0[2].dark(0.25 + 0.12 * ((column + row) % 2) as f32)
    } else if x * x + y * y < 0.3 {
        tones.0[0].light(0.25)
    } else {
        tones.at(row as f32 / 7. + 0.15).dark(0.06 * ((column * 3 + row) % 3) as f32)
    }
}

impl Tile {
    fn fly(&self, age: f32, [x, y]: [f32; 2], ink: Ink, stage: &Stage, pen: &mut Pen) {
        let rise = (age * 2.2).min(1.);
        let x = x + age.powf(1.35) * (stage.width - 66.) * self.reach;
        let y = mix(y, stage.height / 2. - 3. + self.lift * 16., rise) + (age * 6. + self.phase).sin() * 4. * age;
        let y = y.clamp(1., stage.height - 9.);
        let side = SIDE * (1. + 0.8 * (age * 4.).min(1.));
        let ink = ink.clear(1. - age.powi(3));
        if stage.variant != TURNING {
            return pen.rect([x, y, side, side], 1.3, ink);
        }
        let turn = age * 7. * self.reach;
        let corner = |corner: usize| {
            let (sin, cos) = (turn + corner as f32 * FRAC_PI_2 + FRAC_PI_4).sin_cos();
            [x + SIDE / 2. + cos * side * 0.72, y + SIDE / 2. + sin * side * 0.72]
        };
        pen.fill(&Shape::of(&[0, 1, 2, 3].map(corner)), ink);
    }
}

impl Visual for Mosaic {
    fn step(&mut self, sound: &Sound, stage: &Stage) {
        let count = (stage.width / STEP).ceil() as usize;
        self.columns.resize(count, 0.);
        for (place, level) in self.columns.iter_mut().enumerate() {
            let wanted = sound.band(place as f32 / count as f32 * 0.95);
            *level = near(*level, wanted, stage.passed, stage.choose(0.26, 0.7));
        }
        self.due += stage.passed * sound.power * stage.choose(20., 7.) + sound.hit * 3.;
        while self.due > 1. {
            self.due -= 1.;
            let picked = (self.random.next() * self.tiles.len() as f32) as usize % self.tiles.len();
            let tile = &mut self.tiles[picked];
            if tile.flight.is_none() && tile.shown > 0.8 {
                (tile.flight, tile.shown) = (Some(0.), 0.);
            }
        }
        for tile in &mut self.tiles {
            match tile.flight {
                Some(age) => {
                    let age = age + stage.passed / stage.choose(2.6, 4.5);
                    tile.flight = (age <= 1.).then_some(age);
                }
                None => tile.shown = (tile.shown + stage.passed * 1.6).min(1.),
            }
        }
    }

    fn paint(&self, _: &Sound, stage: &Stage, tones: &Tones, pen: &mut Pen) {
        let top = stage.height / 2. - 21.6;
        if stage.variant == RIBBON {
            for (place, level) in self.columns.iter().enumerate() {
                let high = unit(level * 1.1) * 4. + 0.6;
                for row in 0..COVER_SIDE {
                    let near = unit(high - (row as f32 - 3.5).abs() + 0.5);
                    let strength = if place < COVER_SIDE { 1. } else { 0.1 + 0.8 * near };
                    let ink = color(place % COVER_SIDE, row, stage, tones).clear(strength);
                    pen.rect([LEFT + place as f32 * STEP, top + row as f32 * STEP, SIDE, SIDE], 1., ink);
                }
            }
            return;
        }
        for (place, tile) in self.tiles.iter().enumerate() {
            let (column, row) = (place % COVER_SIDE, place / COVER_SIDE);
            let (x, y) = (LEFT + column as f32 * STEP, top + row as f32 * STEP);
            let ink = color(column, row, stage, tones);
            pen.rect([x, y, SIDE, SIDE], 1., ink.clear(0.14 + 0.86 * tile.shown));
            if let Some(age) = tile.flight {
                tile.fly(age, [x, y], ink, stage, pen);
            }
        }
    }
}
