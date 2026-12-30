use super::random::Random;
use super::{Ink, Pen, Stage, Tones, Visual};
use yncorkit_audio::Sound;

const LENGTH: usize = 260;
const STEPS: [f32; 3] = [26., 20., 15.];
const FEET: [f32; 3] = [10., 6., 1.];
const PARTS: [f32; 3] = [0.62, 0.52, 0.46];
const PLACES: [f32; 3] = [0.35, 0.7, 1.];
const SHADES: [f32; 3] = [0.12, 0.3, 0.55];

pub struct Mountains {
    ranges: [Vec<f32>; 3],
    moved: f32,
    count: u32,
}

impl Default for Mountains {
    fn default() -> Self {
        let ranges = [3, 4, 5].map(|seed| {
            let mut random = Random::new(seed);
            (0..LENGTH).map(|_| 0.25 + 0.3 * random.next()).collect()
        });
        Self { ranges, moved: 0., count: 0 }
    }
}

impl Visual for Mountains {
    fn step(&mut self, sound: &Sound, stage: &Stage) {
        self.moved += stage.passed * if stage.is_calm { 3. } else { 6. };
        while self.moved > 1. {
            self.moved -= 1.;
            let levels = [sound.treble * 1.5, sound.middle * 1.15, sound.bass];
            for (at, (range, level)) in self.ranges.iter_mut().zip(levels).enumerate() {
                self.count = self.count.wrapping_add(1);
                let change = ((self.count % 10_000) as f32 * 1.9 + at as f32 * 2.).sin().powi(2);
                range.rotate_left(1);
                range[LENGTH - 1] = (level * (0.62 + 0.42 * change)).clamp(0., 1.);
            }
        }
    }

    fn paint(&self, sound: &Sound, stage: &Stage, tones: &Tones, pen: &mut Pen) {
        let (width, height) = (stage.width, stage.height);
        if stage.variant < 2 {
            let (x, y, radius) = (width * 0.76, height * 0.4, height * 0.2 + sound.beat * 3.2);
            let light = tones.0[0];
            pen.dot(x, y, radius + 5., light.clear(0.2));
            pen.dot(x, y, radius, light);
            if stage.variant == 1 {
                pen.dot(x - radius * 0.5, y - radius * 0.2, radius * 0.86, Ink::from(0x201d1d));
            }
        }
        for (at, range) in self.ranges.iter().enumerate() {
            let step = STEPS[at];
            let count = ((width / step).ceil() as usize + 2).min(LENGTH);
            let points: Vec<_> = (0..count)
                .map(|place| {
                    let level = range[LENGTH - 1 - place];
                    let x = width + step - (place as f32 + self.moved) * step;
                    [x, height - 2. - FEET[at] - level * height * PARTS[at]]
                })
                .collect();
            let ink = tones.at(PLACES[at]).toward(0x181222, SHADES[at]);
            pen.hill(&points, height, ink, ink.toward(0x14101c, 0.35));
        }
    }
}
