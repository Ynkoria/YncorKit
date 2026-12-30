use std::sync::{Mutex, PoisonError};

const ROOM: usize = 1 << 15;

pub struct Ring(Mutex<Content>);

struct Content {
    frames: Vec<[f32; 2]>,
    written: usize,
    pace: u32,
}

impl Default for Ring {
    fn default() -> Self {
        Self(Mutex::new(Content { frames: vec![[0.; 2]; ROOM], written: 0, pace: 48_000 }))
    }
}

impl Ring {
    pub fn add(&self, frames: impl Iterator<Item = [f32; 2]>) {
        let mut content = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        for frame in frames {
            let place = content.written % ROOM;
            content.frames[place] = frame;
            content.written = content.written.wrapping_add(1);
        }
    }

    pub fn forget(&self) {
        let mut content = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        content.frames.fill([0.; 2]);
    }

    pub(crate) fn set_pace(&self, pace: u32) {
        self.0.lock().unwrap_or_else(PoisonError::into_inner).pace = pace;
    }

    pub(crate) fn written(&self) -> usize {
        self.0.lock().unwrap_or_else(PoisonError::into_inner).written
    }

    pub(crate) fn copy(&self, target: &mut [[f32; 2]], delay: f32) -> u32 {
        let content = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        let late = (delay * content.pace as f32) as usize;
        let late = late.min(ROOM - target.len());
        let start = content.written.wrapping_sub(late + target.len());
        for (step, frame) in target.iter_mut().enumerate() {
            *frame = content.frames[start.wrapping_add(step) % ROOM];
        }
        content.pace
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_newest_sound_is_read_with_its_delay() {
        let ring = Ring::default();
        ring.add((0..ROOM + 10).map(|step| [step as f32, 0.]));
        let mut last = [[0.; 2]; 2];
        ring.copy(&mut last, 0.);
        assert_eq!(last.map(|frame| frame[0]), [(ROOM + 8) as f32, (ROOM + 9) as f32]);
        ring.set_pace(1000);
        ring.copy(&mut last, 0.004);
        assert_eq!(last.map(|frame| frame[0]), [(ROOM + 4) as f32, (ROOM + 5) as f32]);
        ring.forget();
        ring.copy(&mut last, 0.);
        assert_eq!(last, [[0.; 2]; 2]);
    }
}
