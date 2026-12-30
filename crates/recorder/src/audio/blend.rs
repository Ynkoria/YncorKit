use super::mixer::Sound;
use yncorkit_video::SoundKind;
use yncorkit_video::writer::Pair;

const BEHIND_VOICE: f32 = 0.45;
const VOICE: f32 = 700.;
const LISTENING: f32 = 0.0006;
const LOWERING: f32 = 0.0006;
const RAISING: f32 = 0.00006;
const HOLD: u32 = 24_000;

pub struct Blend {
    level: f32,
    gain: f32,
    hold: u32,
}

impl Default for Blend {
    fn default() -> Self {
        Self { level: 0., gain: 1., hold: 0 }
    }
}

impl Blend {
    pub fn join(&mut self, parts: &[Sound], count: usize) -> Vec<Pair> {
        let is_voice = |part: &&Sound| part.0 == SoundKind::Microphone;
        let mut sum = vec![[0; 2]; count];
        for (_, sound) in parts.iter().filter(|part| !is_voice(part)) {
            add_sound(&mut sum, sound);
        }
        if let Some((_, voice)) = parts.iter().find(is_voice) {
            for (sound, voice) in sum.iter_mut().zip(voice) {
                *sound = self.add(*sound, *voice);
            }
        }
        sum
    }

    fn add(&mut self, sound: Pair, voice: Pair) -> Pair {
        let loudest = voice[0].unsigned_abs().max(voice[1].unsigned_abs());
        self.level += (f32::from(loudest) - self.level) * LISTENING;
        self.hold = if self.level > VOICE { HOLD } else { self.hold.saturating_sub(1) };
        let (target, pace) = if self.hold > 0 { (BEHIND_VOICE, LOWERING) } else { (1., RAISING) };
        self.gain += (target - self.gain) * pace;
        let part = |side: usize| (f32::from(sound[side]) * self.gain + f32::from(voice[side])) as i16;
        [part(0), part(1)]
    }
}

pub fn add_sound(sum: &mut [Pair], sound: &[Pair]) {
    for (sum, sound) in sum.iter_mut().zip(sound) {
        *sum = [sum[0].saturating_add(sound[0]), sum[1].saturating_add(sound[1])];
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn joined(blend: &mut Blend, voice: i16) -> i16 {
        let parts = [
            (SoundKind::Computer, vec![[10_000; 2]; 96_000]),
            (SoundKind::Microphone, vec![[voice; 2]; 96_000]),
        ];
        blend.join(&parts, 96_000).last().map_or(0, |pair| pair[0])
    }

    #[test]
    fn the_computer_steps_back_while_someone_speaks() {
        let mut blend = Blend::default();
        assert_eq!(joined(&mut blend, 0), 10_000);
        assert!((6_490..=6_510).contains(&joined(&mut blend, 2_000)));
        joined(&mut blend, 0);
        assert!(joined(&mut blend, 0) > 9_900);
    }

    #[test]
    fn a_single_sound_is_left_alone() {
        let sound = vec![[30_000, 5]; 3];
        assert_eq!(Blend::default().join(&[(SoundKind::Microphone, sound.clone())], sound.len()), sound);
    }
}
