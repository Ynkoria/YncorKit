use serde::{Deserialize, Serialize};
use std::sync::atomic::{AtomicU32, AtomicUsize, Ordering};
use yncorkit_platform::cues;

pub use yncorkit_platform::cues::Cue;

const WHOLE: u32 = 100;

static VOLUME: AtomicU32 = AtomicU32::new(0);
static QUIET: AtomicUsize = AtomicUsize::new(0);

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct SoundSettings {
    pub enabled: bool,
    pub volume: u32,
}

impl Default for SoundSettings {
    fn default() -> Self {
        Self { enabled: true, volume: 50 }
    }
}

impl SoundSettings {
    pub fn apply(self) {
        let volume = if self.enabled { self.volume.min(WHOLE) } else { 0 };
        VOLUME.store(volume, Ordering::Relaxed);
    }
}

pub fn play(cue: Cue) {
    let volume = VOLUME.load(Ordering::Relaxed);
    if volume > 0 && QUIET.load(Ordering::Relaxed) == 0 {
        cues::play(cue, loudness(volume));
    }
}

pub fn play_result(is_problem: bool) {
    play(if is_problem { Cue::Problem } else { Cue::Done });
}

fn loudness(volume: u32) -> f32 {
    (volume as f32 / WHOLE as f32).powi(2)
}

pub struct Quiet;

impl Quiet {
    pub fn keep() -> Self {
        QUIET.fetch_add(1, Ordering::Relaxed);
        cues::hush();
        Self
    }
}

impl Drop for Quiet {
    fn drop(&mut self) {
        QUIET.fetch_sub(1, Ordering::Relaxed);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_higher_volume_is_louder_and_never_above_whole() {
        assert_eq!(loudness(WHOLE), 1.);
        assert_eq!(loudness(50), 0.25);
    }

    #[test]
    fn it_stays_quiet_until_the_last_recording_ends() {
        let (video, replay) = (Quiet::keep(), Quiet::keep());
        drop(video);
        assert_eq!(QUIET.load(Ordering::Relaxed), 1);
        drop(replay);
        assert_eq!(QUIET.load(Ordering::Relaxed), 0);
    }
}
