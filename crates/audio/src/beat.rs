use super::manner::Manner;
use super::sound::Sound;

const ABOVE: f32 = 1.45;
const LEAST: f32 = 0.14;
const MEMORY: f32 = 0.35;

#[derive(Default)]
pub struct Beat {
    average: f32,
    last: f32,
}

impl Beat {
    pub fn read(&mut self, sound: &mut Sound, bass: Option<f32>, loudest: f32, passed: f32, manner: &Manner) {
        sound.beat *= (-passed / manner.beat_fall()).exp();
        sound.hit = 0.;
        let Some(bass) = bass else {
            return;
        };
        let is_strong = bass > self.average * ABOVE && bass > loudest * LEAST;
        let is_late = sound.time < self.last || sound.time - self.last > manner.beat_pause();
        if is_strong && is_late {
            self.last = sound.time;
            sound.hit = (0.55 + bass / loudest * 0.5).min(1.) * manner.beat_strength();
            sound.beat = sound.beat.max(sound.hit);
        }
        self.average += (bass - self.average) * (1. - (-passed / MEMORY).exp());
    }
}
