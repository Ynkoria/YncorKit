use crate::taskbar::visuals::kit::{near, unit};
use crate::taskbar::visuals::shape::Shape;
use crate::taskbar::visuals::{Ink, Pen, Stage, Tones, Visual, WHITE};
use yncorkit_audio::Sound;

const SWEEP: u32 = 1;
const ECHO: u32 = 2;
const THICK: f32 = 5.4;
const BANDS: [f32; 5] = [0.04, 0.24, 0.44, 0.6, 0.74];
const LETTERS: [&[&[[f32; 2]]]; 5] = [
    &[&[[0., 0.], [0.5, 0.52], [1., 0.]], &[[0.5, 0.52], [0.5, 1.]]],
    &[&[[0., 1.], [0., 0.], [1., 1.], [1., 0.]]],
    &[&[[1., 0.], [0.22, 0.], [0., 0.22], [0., 0.78], [0.22, 1.], [1., 1.]]],
    &[&[
        [0.5, 0.],
        [0.78, 0.],
        [1., 0.22],
        [1., 0.78],
        [0.78, 1.],
        [0.22, 1.],
        [0., 0.78],
        [0., 0.22],
        [0.22, 0.],
        [0.5, 0.],
    ]],
    &[
        &[[0., 1.], [0., 0.], [0.8, 0.], [1., 0.2], [1., 0.4], [0.82, 0.58], [0., 0.58]],
        &[[0.55, 0.58], [1., 1.]],
    ],
];

#[derive(Default)]
pub struct Wordmark {
    levels: [f32; 5],
    sweep: f32,
}

struct Lettering {
    corner: [f32; 2],
    size: [f32; 2],
    step: f32,
}

impl Lettering {
    fn new(stage: &Stage) -> Self {
        let tall = if stage.variant == ECHO { 24. } else { 28. };
        let wide = (tall * 1.5_f32).min((stage.width - 20.) / 6.2);
        let gap = (wide * 0.42).min(18.);
        let long = wide * 5. + gap * 4.;
        let corner = [(stage.width - long) / 2., (stage.height - tall) / 2.];
        Self { corner, size: [wide, tall], step: wide + gap }
    }

    fn put(&self, letter: usize, grown: f32, thick: f32, ink: Ink, pen: &mut Pen) {
        let ([x, y], [wide, tall]) = (self.corner, self.size);
        let x = x + letter as f32 * self.step + wide / 2.;
        let mut shape = Shape::default();
        for line in LETTERS[letter] {
            let spot = |[across, down]: &[f32; 2]| {
                [x + (across - 0.5) * wide * grown, y + tall / 2. + (down - 0.5) * tall * grown]
            };
            shape.points(&line.iter().map(spot).collect::<Vec<_>>());
        }
        pen.trace(&shape, thick, ink);
    }
}

impl Wordmark {
    fn sides(sound: &Sound, stage: &Stage, tones: &Tones, lettering: &Lettering, pen: &mut Pen) {
        let from = lettering.corner[0];
        let reach = (from - 14.).min(stage.width * 0.3);
        if reach <= 16. {
            return;
        }
        for line in 0..3 {
            let long = reach * (0.12 + 0.85 * sound.band(0.1 + line as f32 * 0.3));
            let y = stage.height / 2. - 10. + line as f32 * 10.;
            let ink = tones.at(line as f32 / 2.).clear(0.75);
            for x in [from - 12. - long, stage.width - from + 12.] {
                pen.rect([x - 1.2, y - 1.2, long + 2.4, 2.4], 1.2, ink);
            }
        }
    }
}

impl Visual for Wordmark {
    fn step(&mut self, sound: &Sound, stage: &Stage) {
        for (level, band) in self.levels.iter_mut().zip(BANDS) {
            *level = near(*level, unit(sound.band(band) * 1.75), stage.passed, stage.choose(0.11, 0.4));
        }
        self.sweep = (self.sweep + stage.passed * stage.choose(0.18 + sound.power * 0.5, 0.12)) % 1.3;
    }

    fn paint(&self, sound: &Sound, stage: &Stage, tones: &Tones, pen: &mut Pen) {
        let lettering = Lettering::new(stage);
        Self::sides(sound, stage, tones, &lettering, pen);
        let ([x, y], [wide, tall]) = (lettering.corner, lettering.size);
        for (letter, level) in self.levels.iter().enumerate() {
            let ink = tones.at(letter as f32 / 4.);
            if stage.variant == ECHO {
                for ring in (1..=3).rev() {
                    let ring = ring as f32;
                    let faint = ink.clear((0.42 - 0.1 * ring) * unit(level * 1.4));
                    lettering.put(letter, 1. + ring * 0.17 * level, 1.6, faint, pen);
                }
                lettering.put(letter, 1., 4.4, ink.light(0.2).clear(0.6 + 0.4 * level), pen);
                continue;
            }
            lettering.put(letter, 1., THICK, ink.dark(0.62), pen);
            if stage.variant == SWEEP {
                lettering.put(letter, 1., THICK, ink.clear(0.2 + 0.55 * level), pen);
                let start = x - 40. + self.sweep * (lettering.step * 5. + 40.);
                for part in 0..5 {
                    let part = part as f32;
                    let strength = (1. - (part - 2.).abs() / 3.) * (0.35 + 0.65 * sound.power);
                    pen.within([start + part * 4., 0., 4., stage.height], |pen| {
                        lettering.put(letter, 1., THICK, ink.light(0.5).clear(strength), pen);
                    });
                }
                continue;
            }
            let left = x + letter as f32 * lettering.step - 5.;
            let line = y + tall + 3. - level * (tall + 6.);
            pen.within([left, line, wide + 10., stage.height], |pen| {
                lettering.put(letter, 1., THICK, ink.light(0.15), pen);
            });
            if *level > 0.08 {
                pen.within([left, line, wide + 10., 1.8], |pen| lettering.put(letter, 1., THICK, WHITE, pen));
            }
        }
    }
}
