use crate::taskbar::visuals::kit::unit;
use crate::taskbar::visuals::random::Random;
use crate::taskbar::visuals::{Pen, Stage, Tones, Visual};
use std::f32::consts::PI;
use yncorkit_audio::Sound;

const PLATES: [[f32; 4]; 8] = [
    [4., 1., 7., 2.],
    [6., 2., 3., 1.],
    [9., 1., 5., 2.],
    [5., 3., 8., 1.],
    [8., 2., 11., 1.],
    [3., 2., 10., 3.],
    [7., 3., 12., 1.],
    [11., 2., 6., 1.],
];
const DENSITY: [f32; 3] = [2.3, 3.6, 1.1];
const SIZES: [f32; 3] = [1.5, 1.2, 2.4];
const MOST: usize = 1500;

pub struct Sand {
    grains: Vec<[f32; 2]>,
    random: Random,
    plate: usize,
    beats: u32,
    shake: f32,
}

impl Default for Sand {
    fn default() -> Self {
        Self { grains: Vec::new(), random: Random::new(9), plate: 0, beats: 0, shake: 0. }
    }
}

impl Visual for Sand {
    fn step(&mut self, sound: &Sound, stage: &Stage) {
        let count = ((stage.width * DENSITY[stage.variant as usize % 3]) as usize).min(MOST);
        let random = &mut self.random;
        self.grains.resize_with(count, || [random.next(), random.next()]);
        if sound.hit > 0. {
            self.beats += 1;
            if self.beats.is_multiple_of(if stage.is_calm { 8 } else { 4 }) {
                self.plate = (self.plate + 1 + (sound.middle * 5.) as usize) % PLATES.len();
                self.shake = 1.;
            }
        }
        self.shake *= (-stage.passed / 0.25).exp();
        let go = stage.pace() * unit(sound.power * 2.6);
        if go <= 0. {
            return;
        }
        let [a, b, c, d] = PLATES[self.plate];
        let (wide, narrow) = (stage.width / 300. * PI, 48. / stage.width);
        for grain in &mut self.grains {
            let [x, y] = *grain;
            let [(a_sin, a_cos), (c_sin, c_cos)] = [a, c].map(|times| (times * wide * x).sin_cos());
            let [(b_sin, b_cos), (d_sin, d_cos)] = [b, d].map(|times| (times * PI * y).sin_cos());
            let force = a_cos * b_cos - c_cos * d_cos;
            let across = c * c_sin * d_cos - a * a_sin * b_cos;
            let down = d * c_cos * d_sin - b * a_cos * b_sin;
            let loose = force.abs() * 0.3 + self.shake * 0.9 + 0.035 + 0.28 * sound.beat;
            grain[0] += (-force * across * 0.336 + (random.next() - 0.5) * loose * 5.) * go * narrow;
            grain[1] += (-force * down * 0.9 + (random.next() - 0.5) * loose * 5.) * go;
            for side in grain {
                if !(0. ..=1.).contains(side) {
                    *side = random.next();
                }
            }
        }
    }

    fn paint(&self, _: &Sound, stage: &Stage, tones: &Tones, pen: &mut Pen) {
        let size = SIZES[stage.variant as usize % 3];
        let inks = [tones.0[0].light(0.25), tones.0[1], tones.0[2]].map(|ink| ink.clear(0.95));
        for (place, [x, y]) in self.grains.iter().enumerate() {
            let x = 2. + x * (stage.width - 4.) - size / 2.;
            let y = 3. + y * (stage.height - 6.) - size / 2.;
            pen.rect([x, y, size, size], 0., inks[place % 3]);
        }
    }
}
