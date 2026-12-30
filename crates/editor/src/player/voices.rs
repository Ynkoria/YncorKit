use crate::Track;
use super::engine::Engine;
use std::time::{Duration, Instant};
use yncorkit_video::Result;

const TOLERANCE: Duration = Duration::from_millis(120);
const PATIENCE: Duration = Duration::from_secs(2);

pub struct Voices {
    engines: Vec<Engine>,
    used: usize,
    checked: Instant,
}

impl Voices {
    pub fn new() -> Self {
        Self { engines: Vec::new(), used: 0, checked: Instant::now() }
    }

    pub fn load(&mut self, tracks: &[Track]) -> Result<()> {
        let separate = tracks.iter().filter(|track| track.kind.is_some());
        let mut count = 0;
        for track in separate {
            if count == self.engines.len() {
                self.engines.push(Engine::sound()?);
            }
            self.engines[count].load(&track.path)?;
            count += 1;
        }
        self.used = count;
        self.engines[count..].iter().try_for_each(Engine::pause)
    }

    pub fn is_ready(&self) -> bool {
        self.engines().iter().all(|engine| engine.is_ready() && !engine.is_seeking())
    }

    pub fn go_to(&self, place: Duration, pace: f64, tracks: &[Track]) -> Result<()> {
        let separate = tracks.iter().filter(|track| track.kind.is_some());
        for (engine, track) in self.engines().iter().zip(separate) {
            engine.go_to(place, pace, track.volume)?;
        }
        Ok(())
    }

    pub fn play(&self, is_on: bool) -> Result<()> {
        self.engines().iter().try_for_each(|engine| if is_on { engine.play() } else { engine.pause() })
    }

    pub fn follow(&mut self, place: Duration) -> Result<()> {
        if self.checked.elapsed() < PATIENCE {
            return Ok(());
        }
        self.checked = Instant::now();
        for engine in self.engines() {
            if !engine.is_over() && engine.time().abs_diff(place) > TOLERANCE {
                engine.jump(place)?;
            }
        }
        Ok(())
    }

    fn engines(&self) -> &[Engine] {
        &self.engines[..self.used]
    }
}
