use yncorkit_video::writer::Pair;
use std::collections::VecDeque;

const TOLERANCE: i64 = 960;
const LONGEST: usize = 48_000 * 4;

#[derive(Default)]
pub struct Track {
    parts: VecDeque<Part>,
}

struct Part {
    place: i64,
    sound: VecDeque<Pair>,
}

impl Part {
    fn end(&self) -> i64 {
        self.place + self.sound.len() as i64
    }
}

impl Track {
    pub fn add(&mut self, place: i64, sound: impl Iterator<Item = Pair>) {
        match self.parts.back_mut() {
            Some(last) if (last.end() - place).abs() <= TOLERANCE => last.sound.extend(sound),
            _ => self.parts.push_back(Part { place, sound: sound.collect() }),
        }
        while self.parts.iter().map(|part| part.sound.len()).sum::<usize>() > LONGEST {
            self.parts.pop_front();
        }
    }

    pub fn move_into(&mut self, place: i64, target: &mut [Pair]) {
        let end = place + target.len() as i64;
        while let Some(part) = self.parts.front_mut() {
            let late = (place - part.place).clamp(0, part.sound.len() as i64);
            part.sound.drain(..late as usize);
            part.place += late;
            if part.place >= end {
                return;
            }
            if !part.sound.is_empty() {
                let start = (part.place - place) as usize;
                let count = part.sound.len().min(target.len() - start);
                for (place, sound) in target[start..].iter_mut().zip(part.sound.drain(..count)) {
                    *place = sound;
                }
                part.place += count as i64;
            }
            if !part.sound.is_empty() {
                return;
            }
            if self.parts.len() == 1 && self.parts[0].place >= end {
                return;
            }
            self.parts.pop_front();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn read(track: &mut Track, place: i64, count: usize) -> Vec<i16> {
        let mut target = vec![[0; 2]; count];
        track.move_into(place, &mut target);
        target.iter().map(|pair| pair[0]).collect()
    }

    #[test]
    fn silence_fills_the_gaps() {
        let mut track = Track::default();
        track.add(2, [[5, 5]; 3].into_iter());
        track.add(5000, [[7, 7]; 2].into_iter());
        assert_eq!(read(&mut track, 0, 4), [0, 0, 5, 5]);
        assert_eq!(read(&mut track, 4, 4), [5, 0, 0, 0]);
        assert_eq!(read(&mut track, 4999, 4), [0, 7, 7, 0]);
        assert_eq!(read(&mut track, 5003, 2), [0, 0]);
    }

    #[test]
    fn small_shifts_do_not_tear_the_sound() {
        let mut track = Track::default();
        track.add(0, [[1, 1]; 100].into_iter());
        track.add(104, [[2, 2]; 100].into_iter());
        let sound = read(&mut track, 0, 200);
        assert_eq!((sound[99], sound[100], sound[199]), (1, 2, 2));
    }

    #[test]
    fn old_sound_is_left_out() {
        let mut track = Track::default();
        track.add(0, (0..10).map(|value| [value; 2]));
        assert_eq!(read(&mut track, 6, 5), [6, 7, 8, 9, 0]);
    }
}
