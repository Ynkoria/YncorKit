use super::{Pen, Stage, Tones, Visual};
use yncorkit_audio::Sound;

const STEP: f32 = 3.;
const MOST_STEPS: usize = 360;
const LINE: f32 = 2.4;

#[derive(Default)]
pub struct EdgeLight;

impl Visual for EdgeLight {
    fn step(&mut self, _: &Sound, _: &Stage) {}

    fn paint(&self, sound: &Sound, stage: &Stage, tones: &Tones, pen: &mut Pen) {
        let (width, height) = (stage.width, stage.height);
        let count = ((width / STEP) as usize).clamp(8, MOST_STEPS);
        let edges: &[bool] = match stage.variant {
            1 => &[true],
            2 => &[false, true],
            _ => &[false],
        };
        for is_below in edges {
            for step in 0..count {
                let part = step as f32 / (count - 1) as f32;
                let levels = [0., 0.04, -0.04].map(|away| sound.band(part * 0.9 + away));
                let level = levels.iter().sum::<f32>() / 3.;
                let ink = tones.at(0.5 + 0.5 * (part * 3.2 + sound.time * 0.35).sin());
                let deep = 6. + level * height * 0.48;
                let left = (width * step as f32 / count as f32).round();
                let right = (width * (step + 1) as f32 / count as f32).round();
                let (soft, none) = (ink.clear(0.1 + 0.5 * level), ink.clear(0.));
                let line = ink.toward(0xffffff, 0.25).clear(0.35 + 0.65 * level);
                if *is_below {
                    pen.fading([left, height - deep, right - left, deep], 0., none, soft);
                    pen.rect([left, height - LINE, right - left, LINE], 0., line);
                } else {
                    pen.fading([left, 0., right - left, deep], 0., soft, none);
                    pen.rect([left, 0., right - left, LINE], 0., line);
                }
            }
        }
    }
}
