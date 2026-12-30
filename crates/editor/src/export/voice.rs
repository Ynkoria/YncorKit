use yncorkit_video::reader::{Reader, bytes_of, ticks};
use yncorkit_video::clock::SECOND;
use yncorkit_video::types::{SOUND_PACE, sound};
use yncorkit_video::writer::Pair;
use yncorkit_video::Result;
use crate::{Piece, Track};
use std::collections::VecDeque;
use super::stretch::Stretch;

const KEPT: i64 = 4096;

struct Feed {
    reader: Reader,
    sound: VecDeque<Pair>,
    first: Option<i64>,
    start: i64,
    is_over: bool,
}

struct Voice {
    feed: Feed,
    stretch: Option<Stretch>,
    ready: VecDeque<Pair>,
    made: i64,
    volume: u32,
}

impl Feed {
    fn open(piece: &Piece, track: &Track) -> Result<Self> {
        let reader = Reader::open(&track.path, None)?;
        reader.read_sound(&sound()?)?;
        reader.go_to(ticks(piece.starts_at()))?;
        let start = frames(ticks(piece.starts_at()));
        Ok(Self { reader, sound: VecDeque::new(), first: None, start, is_over: false })
    }

    fn read(&mut self, from: i64, count: usize) -> Result<Vec<Pair>> {
        let from = from + self.start;
        let end = from + count as i64;
        while !self.is_over && self.end().is_none_or(|known| known < end) {
            match self.reader.next_sound()? {
                Some(shot) => {
                    self.first.get_or_insert(frames(shot.time));
                    bytes_of(&shot.sample, |bytes| {
                        let pairs = bytes.as_chunks::<4>().0.iter();
                        self.sound.extend(pairs.map(|&[a, b, c, d]| {
                            [i16::from_le_bytes([a, b]), i16::from_le_bytes([c, d])]
                        }));
                    })?;
                }
                None => self.is_over = true,
            }
        }
        let first = self.first.unwrap_or(from);
        let sound = (from..end).map(|place| {
            let place = usize::try_from(place - first).ok();
            place.and_then(|place| self.sound.get(place)).copied().unwrap_or_default()
        });
        let sound = sound.collect();
        let old = (from - KEPT - first).clamp(0, self.sound.len() as i64);
        self.sound.drain(..old as usize);
        self.first = self.first.map(|first| first + old);
        Ok(sound)
    }

    fn end(&self) -> Option<i64> {
        self.first.map(|first| first + self.sound.len() as i64)
    }
}

impl Voice {
    fn open_all(piece: &Piece) -> Result<Vec<Self>> {
        let heard = piece.tracks.iter().filter(|track| track.volume > 0);
        heard.map(|track| Self::open(piece, track)).collect()
    }

    fn open(piece: &Piece, track: &Track) -> Result<Self> {
        Ok(Self {
            feed: Feed::open(piece, track)?,
            stretch: (piece.speed != 100).then(|| Stretch::new(piece.pace())),
            ready: VecDeque::new(),
            made: 0,
            volume: track.volume,
        })
    }

    fn take(&mut self, count: usize) -> Result<Vec<Pair>> {
        let feed = &mut self.feed;
        let mut sound = match &mut self.stretch {
            Some(stretch) => {
                while self.ready.len() < count {
                    let part = stretch.next(&mut |from, count| feed.read(from, count))?;
                    self.ready.extend(part);
                }
                self.ready.drain(..count).collect()
            }
            None => feed.read(self.made, count)?,
        };
        self.made += count as i64;
        if self.volume != 100 {
            let part = |value: i16| (i32::from(value) * self.volume as i32 / 100) as i16;
            sound.iter_mut().for_each(|pair| *pair = pair.map(part));
        }
        Ok(sound)
    }
}

#[derive(Default)]
pub struct Sounds {
    voices: Vec<Voice>,
    done: u64,
}

impl Sounds {
    pub fn open(&mut self, piece: &Piece) -> Result<()> {
        self.voices = Voice::open_all(piece)?;
        Ok(())
    }

    pub fn until(&mut self, time: i64) -> Result<Option<(u64, Vec<Pair>)>> {
        let (start, end) = (self.done, frames(time) as u64);
        if end <= start {
            return Ok(None);
        }
        self.done = end;
        Ok(Some((start, joined(&mut self.voices, (end - start) as usize)?)))
    }
}

fn joined(voices: &mut [Voice], count: usize) -> Result<Vec<Pair>> {
    let mut sum = vec![[0i16; 2]; count];
    for voice in voices {
        for (sum, sound) in sum.iter_mut().zip(voice.take(count)?) {
            *sum = [sum[0].saturating_add(sound[0]), sum[1].saturating_add(sound[1])];
        }
    }
    Ok(sum)
}

fn frames(time: i64) -> i64 {
    time * i64::from(SOUND_PACE) / SECOND
}
