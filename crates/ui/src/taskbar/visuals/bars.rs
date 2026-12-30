use super::{Pen, Stage, Tones, Visual};
use yncorkit_audio::Sound;

const STEP: f32 = 8.;
const FALL: f32 = 0.55;
const DOTS: i32 = 7;

#[derive(Default)]
pub struct Bars {
    peaks: Vec<f32>,
}

fn part(place: usize, count: usize) -> f32 {
    place as f32 / (count.max(2) - 1) as f32
}

impl Visual for Bars {
    fn step(&mut self, sound: &Sound, stage: &Stage) {
        let count = ((stage.width / STEP).round() as usize).max(8);
        self.peaks.resize(count, 0.);
        for (place, peak) in self.peaks.iter_mut().enumerate() {
            *peak = sound.band(part(place, count)).max(*peak - stage.passed * FALL);
        }
    }

    fn paint(&self, sound: &Sound, stage: &Stage, tones: &Tones, pen: &mut Pen) {
        let (height, count) = (stage.height, self.peaks.len().max(1));
        let step = stage.width / count as f32;
        let width = step * 0.62;
        for (place, peak) in self.peaks.iter().enumerate() {
            let at = part(place, count);
            let (level, ink) = (sound.band(at), tones.at(at));
            let x = place as f32 * step + (step - width) / 2.;
            let length = (level * (height - 10.)).max(2.5);
            match stage.variant {
                1 => pen.rect([x, (height - length) / 2., width, length], 3., ink),
                2 => {
                    let gap = (height - 10.) / DOTS as f32;
                    let lit = ((level * DOTS as f32).round() as i32).max(1);
                    for dot in 0..DOTS {
                        let ink = if dot < lit { ink } else { ink.clear(0.13) };
                        pen.dot(x + width / 2., height - 6. - dot as f32 * gap, gap.min(step) * 0.35, ink);
                    }
                }
                _ => {
                    pen.rect([x, height - 3. - length, width, length], 2.5, ink);
                    if *peak > 0.06 {
                        let y = height - 7. - peak * (height - 12.);
                        pen.rect([x, y, width, 1.6], 0., ink.clear(0.75));
                    }
                }
            }
        }
    }
}
