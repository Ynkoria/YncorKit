use super::tools::{QUARTER, on};
use super::{Figure, Spot};
use crate::taskbar::visuals::kit::{near, unit};
use crate::taskbar::visuals::random::Random;
use crate::taskbar::visuals::{Ink, Pen, Tones};
use std::f32::consts::{PI, TAU};
use yncorkit_audio::Sound;

const DIAMONDS: u32 = 1;
const HEXAGONS: u32 = 2;
const ROWS: usize = 9;

#[derive(Debug, Default)]
pub struct Tiles {
    variant: Option<u32>,
    stones: Vec<Stone>,
    waves: Vec<f32>,
}

#[derive(Debug)]
struct Stone {
    at: [f32; 2],
    far: f32,
    band: f32,
    size: f32,
    turn: f32,
    wanted: f32,
    color: f32,
}

impl Tiles {
    fn lay(&mut self, spot: &Spot) {
        self.variant = Some(spot.variant);
        self.waves.clear();
        self.stones.clear();
        let mut random = Random::new(spot.seed(61, 1));
        let is_hexagon = spot.variant == HEXAGONS;
        let step = if is_hexagon { 27. } else { 26. };
        for (column, row) in (0..ROWS).flat_map(|column| (0..ROWS).map(move |row| (column, row))) {
            let (across, down) = (column as f32 * step, row as f32 * step);
            let at = if is_hexagon {
                [step * 0.55 + across + (row % 2) as f32 * step / 2., step * 0.5 + down * 0.87]
            } else {
                [step / 2. + across, step / 2. + down]
            };
            let far = at[0].hypot(at[1]) * 0.45 / 200. + (at[0] + at[1]) * 0.55 / 255.;
            if far < 0.93 + 0.12 * random.next() {
                let band = unit(far * 0.8 + (random.next() - 0.5) * 0.22);
                self.stones.push(Stone { at, far, band, size: 0.3, turn: 0., wanted: 0., color: random.next() });
            }
        }
    }
}

impl Stone {
    fn paint(&self, variant: u32, tones: &Tones, pen: &mut Pen) {
        let side = self.turn.cos();
        let wide = side.abs().max(0.06);
        let front = tones.at(unit(self.far * 0.8 + self.color * 0.22 - 0.04));
        let ink = if side > 0. { front } else { front.mix(tones.at(unit(1. - self.far)), 0.75) };
        let ink = ink.dark((1. - wide) * 0.45);
        pen.moved(self.at, -QUARTER / 2., [wide, 1.], |pen| {
            pen.moved([0., 0.], QUARTER / 2., [self.size, self.size], |pen| face(variant, ink, pen));
        });
    }
}

fn face(variant: u32, ink: Ink, pen: &mut Pen) {
    match variant {
        DIAMONDS => {
            let diamond = |half: f32| [[-half, 0.], [0., -half], [half, 0.], [0., half]];
            pen.shape(&diamond(17.), ink.dark(0.3));
            pen.shape(&diamond(17.)[..3], ink.light(0.12));
            pen.shape(&diamond(17. * 0.55), ink);
        }
        HEXAGONS => {
            for (radius, ink) in [(14.6, ink.dark(0.34)), (11.6, ink), (5.2, ink.light(0.3))] {
                let points: [[f32; 2]; 6] =
                    std::array::from_fn(|corner| on(radius, corner as f32 * TAU / 6. + QUARTER / 3.));
                pen.shape(&points, ink);
            }
        }
        _ => {
            let half = 12.4;
            pen.shape(&[[-half, -half], [half - 2., -half], [-half, half - 2.]], ink.light(0.14));
            pen.shape(&[[half, half], [half, 2. - half], [2. - half, half]], ink.dark(0.26));
        }
    }
}

impl Figure for Tiles {
    fn step(&mut self, sound: &Sound, spot: &Spot) {
        if self.variant != Some(spot.variant) {
            self.lay(spot);
        }
        if sound.hit > 0. {
            self.waves.push(-0.05);
        }
        for wave in &mut self.waves {
            let old = *wave;
            *wave += spot.passed * spot.choose(1.25, 0.45);
            for stone in self.stones.iter_mut().filter(|stone| stone.far > old && stone.far <= *wave) {
                stone.wanted += PI;
            }
        }
        self.waves.retain(|wave| *wave < 1.1);
        for stone in &mut self.stones {
            let size = unit(0.36 + sound.band(stone.band) * 1.2 - stone.far * 0.14);
            stone.size = near(stone.size, size, spot.passed, 0.11);
            stone.turn = near(stone.turn, stone.wanted, spot.passed, spot.choose(0.13, 0.45));
            if stone.turn > TAU {
                (stone.turn, stone.wanted) = (stone.turn - TAU, stone.wanted - TAU);
            }
        }
    }

    fn paint(&self, _: &Sound, spot: &Spot, tones: &Tones, pen: &mut Pen) {
        for stone in &self.stones {
            stone.paint(self.variant.unwrap_or(spot.variant), tones, pen);
        }
    }
}
