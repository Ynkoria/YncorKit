use super::random::Random;
use super::{Pen, Stage, Tones, Visual};
use yncorkit_audio::Sound;

const MOST_BLADES: f32 = 280.;
const NEAREST: f32 = 3.3;
const FLIES: f32 = 14.;
const USUAL: f32 = 300.;

#[derive(Default)]
pub struct Meadow {
    width: f32,
    blades: Vec<Blade>,
    flies: Vec<Fly>,
    wind: f32,
}

struct Blade {
    x: f32,
    height: f32,
    kind: f32,
}

struct Fly {
    x: f32,
    y: f32,
    angle: f32,
    pace: f32,
    glow: f32,
    band: f32,
}

impl Meadow {
    fn grow(&mut self, width: f32) {
        self.width = width;
        let mut random = Random::new(11);
        let step = NEAREST.max(width / MOST_BLADES);
        self.blades = (0..(width / step) as usize)
            .map(|at| Blade {
                x: (at as f32 + random.next() * 0.9) * step,
                height: 0.38 + 0.5 * random.next().powf(1.5),
                kind: random.next(),
            })
            .collect();
        self.flies = (0..(width / USUAL * FLIES).ceil() as usize)
            .map(|_| Fly {
                x: random.next(),
                y: 0.12 + 0.5 * random.next(),
                angle: random.next() * 6.,
                pace: 0.4 + random.next(),
                glow: 0.,
                band: 0.62 + random.next() * 0.38,
            })
            .collect();
    }

    fn lean(&self, x: f32, bass: f32) -> f32 {
        let gust = 0.55 + 0.45 * (x * 0.022 - self.wind * 2.1).sin();
        (0.12 + bass * 1.05) * gust + 0.1 * (x * 0.09 - self.wind * 3.3).sin()
    }
}

impl Visual for Meadow {
    fn step(&mut self, sound: &Sound, stage: &Stage) {
        if (self.width - stage.width).abs() > 0.5 {
            self.grow(stage.width);
        }
        self.wind += stage.passed * (0.6 + sound.bass * 2.2);
        let time = if stage.is_calm { 0.7 } else { 0.16 };
        for fly in &mut self.flies {
            fly.angle += stage.passed * fly.pace;
            fly.x = (fly.x + stage.passed * 0.012 * fly.angle.sin()).rem_euclid(1.);
            let wanted = (sound.band(fly.band) * 2.2 - 0.12).clamp(0., 1.);
            fly.glow += (wanted - fly.glow) * (1. - (-stage.passed / time).exp());
        }
    }

    fn paint(&self, sound: &Sound, stage: &Stage, tones: &Tones, pen: &mut Pen) {
        let height = stage.height;
        for layer in 0..2 {
            for blade in self.blades.iter().skip(layer).step_by(2) {
                let tall = blade.height * height * if layer == 1 { 0.78 } else { 1. };
                let lean = self.lean(blade.x, sound.bass) * (0.7 + blade.kind * 0.6);
                let tip = [blade.x + lean * tall * 0.8, height - tall * (1. - 0.32 * lean * lean)];
                let shade = if layer == 1 { 0.15 } else { 0.5 };
                let ink = tones.at(0.45 + blade.kind * 0.55).toward(0x10141a, shade);
                pen.blade([blade.x, height], [blade.x, height - tall * 0.55], tip, 1.6, ink);
            }
        }
        if stage.variant == 2 {
            return;
        }
        let light = tones.0[0];
        for fly in self.flies.iter().step_by(if stage.variant == 1 { 1 } else { 2 }) {
            let (x, y) = (fly.x * stage.width, (fly.y + 0.07 * (fly.angle * 1.3).sin()) * height);
            pen.dot(x, y, 5.5, light.clear(0.22 * fly.glow));
            pen.dot(x, y, 1.7, light.toward(0xffffff, 0.4).clear(0.12 + 0.88 * fly.glow));
        }
    }
}
