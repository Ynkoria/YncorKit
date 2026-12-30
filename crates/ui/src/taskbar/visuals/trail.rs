use super::{Ink, Pen, Stage, Tones, Visual};
use yncorkit_audio::Sound;

const STEP: f32 = 5.;
const MOST: usize = 400;
const LOOP: f32 = 30.;

#[derive(Default)]
pub struct Trail {
    levels: Vec<f32>,
    at: usize,
    place: f32,
}

impl Visual for Trail {
    fn step(&mut self, sound: &Sound, stage: &Stage) {
        let count = ((stage.width / STEP) as usize).clamp(16, MOST);
        if self.levels.len() != count {
            self.levels = vec![0.; count];
            self.at = usize::MAX;
        }
        self.place = sound.place.unwrap_or_else(|| sound.time % LOOP / LOOP).clamp(0., 1.);
        let at = ((self.place * count as f32) as usize).min(count - 1);
        if at != self.at {
            if self.at == usize::MAX || at < self.at || at > self.at + 3 {
                self.levels[at..].fill(0.);
            }
            self.at = at;
            self.levels[at] = 0.;
        }
        self.levels[at] = self.levels[at].max(sound.loudness * 0.95);
    }

    fn paint(&self, sound: &Sound, stage: &Stage, tones: &Tones, pen: &mut Pen) {
        let height = stage.height;
        let step = stage.width / self.levels.len().max(1) as f32;
        let middle = if stage.variant == 2 { height - 6. } else { height / 2. };
        let rest = Ink::from(0xffffff).clear(0.22);
        for (at, level) in self.levels.iter().enumerate() {
            let x = (at as f32 + 0.5) * step;
            if at > self.at {
                pen.dot(x, middle, 1.2, rest);
                continue;
            }
            let ink = tones.at(at as f32 / self.levels.len() as f32);
            let tall = (level * (height - 12.)).max(2.4);
            match stage.variant {
                1 => {
                    let rows = ((level * 4.).round() as i32).max(1);
                    for row in 0..rows {
                        let away = row as f32 * ((height - 8.) / 8.);
                        pen.dot(x, middle - away, 1.7, ink);
                        if row > 0 {
                            pen.dot(x, middle + away, 1.7, ink);
                        }
                    }
                }
                2 => pen.rect([x - step * 0.31, height - 4. - tall, step * 0.62, tall], 2., ink),
                _ => pen.rect([x - step * 0.31, middle - tall / 2., step * 0.62, tall], 2., ink),
            }
        }
        let (x, light) = (self.place * stage.width, Ink::from(0xffffff));
        pen.rect([x - 1., 5., 2., height - 10.], 1., light);
        pen.dot(x, height / 2., 3. + sound.beat * 2., light);
    }
}
