use crate::taskbar::visuals::kit::near;
use crate::taskbar::visuals::shape::Shape;
use crate::taskbar::visuals::{Paint, Pen, Stage, Tones, Visual};
use std::f32::consts::{PI, TAU};
use yncorkit_audio::Sound;

const RINGS: u32 = 1;
const LEANING: u32 = 2;
const LINE: f32 = 1.9;
const BENDS: usize = 5;

pub struct Moire {
    time: f32,
    bass: f32,
    strength: f32,
}

impl Default for Moire {
    fn default() -> Self {
        Self { time: 0.6, bass: 0., strength: 1. }
    }
}

impl Moire {
    fn rings(&self, width: f32, height: f32, tones: &Tones, pen: &mut Pen) {
        let away = (width * 0.2).min(60.) * (0.35 + 0.5 * self.bass) + 4.;
        let reach = (width / 2.).hypot(height / 2.) + away;
        for (side, ink) in [(-1., tones.0[0]), (1., tones.0[2])] {
            let x = width / 2. + side * away * (self.time * 0.5).cos();
            let y = height / 2. + side * 7. * (self.time * 0.8).sin();
            let mut shape = Shape::default();
            for ring in 0..((reach - 3.) / 4.4).ceil() as usize {
                let radius = 3. + ring as f32 * 4.4;
                if radius <= height / 2. + 9. {
                    shape.dot(x, y, radius);
                    continue;
                }
                let open = ((height / 2. + 9.) / radius).asin();
                for start in [0., PI] {
                    let (sin, cos) = (start - open).sin_cos();
                    shape.go(x + radius * cos, y + radius * sin);
                    shape.arc([x, y], [radius, radius], 0., [start - open, start + open]);
                }
            }
            pen.trace(&shape, 1.7, ink.clear(0.85 * self.strength));
        }
    }

    fn away(&self, x: f32, down: f32, is_leaning: bool) -> f32 {
        if is_leaning {
            let lean = 5. + 13. * self.bass * (self.time * 0.7).sin();
            return (down - 0.5) * lean + 3. * self.time.sin();
        }
        let wave = (x * 0.021 + down * 3.4 + self.time).sin();
        wave * (1.4 + 6.5 * self.bass) + 2. * (self.time * 0.6).sin()
    }
}

impl Visual for Moire {
    fn step(&mut self, sound: &Sound, stage: &Stage) {
        let pace = sound.power * 1.7 + sound.treble * 1.2;
        self.time = (self.time + stage.pace() * pace) % (TAU * 100.);
        self.bass = near(self.bass, sound.bass, stage.passed, stage.choose(0.16, 0.6));
        self.strength = stage.choose(1., 0.42);
    }

    fn paint(&self, _: &Sound, stage: &Stage, tones: &Tones, pen: &mut Pen) {
        let (width, height) = (stage.width, stage.height);
        if stage.variant == RINGS {
            return self.rings(width, height, tones, pen);
        }
        let is_leaning = stage.variant == LEANING;
        for (step, inks) in [(4.6, [tones.0[0], tones.0[1]]), (4.3, [tones.0[1], tones.0[2]])] {
            let is_moving = step < 4.5;
            let rows = if is_moving && !is_leaning { BENDS } else { 1 };
            let mut shape = Shape::default();
            for line in 0..((width + 24.) / step) as usize {
                let x = line as f32 * step - 12.;
                let at = |row: usize| {
                    let down = row as f32 / rows as f32;
                    let away = match (is_moving, is_leaning) {
                        (true, _) => self.away(x, down, is_leaning),
                        (false, true) => -(down - 0.5) * 4.,
                        (false, false) => 0.,
                    };
                    [x + away, height * down]
                };
                let left = (0..=rows).map(at).map(|[x, y]| [x - LINE / 2., y]);
                let right = (0..=rows).rev().map(at).map(|[x, y]| [x + LINE / 2., y]);
                shape.points(&left.chain(right).collect::<Vec<_>>()).close();
            }
            let [first, last] = inks.map(|ink| ink.clear(0.9 * self.strength));
            pen.fill(&shape, Paint::across(0., width, first, last));
        }
    }
}
