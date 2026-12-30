use super::desk::Written;
use super::part::Part;
use super::sound::{Chunk, Playback};
use crate::audio::Blend;
use std::path::PathBuf;
use std::sync::Arc;
use windows::core::Error;
use yncorkit_video::joiner::{Joiner, time_of};
use yncorkit_video::reader::Reader;
use yncorkit_video::sound_file::SoundFile;
use yncorkit_video::types::SOUND_PACE;
use yncorkit_video::{Quality, Result, SoundKind};

const BLOCK: usize = SOUND_PACE as usize / 10;

pub struct Cut {
    pub parts: Vec<Arc<Part>>,
    pub chunks: Vec<Arc<Chunk>>,
    pub written: Written,
    pub heard: Vec<SoundKind>,
    pub start: u64,
    pub end: u64,
    pub rate: u32,
    pub quality: Quality,
    pub path: PathBuf,
}

struct Voices {
    playback: Playback,
    blend: Blend,
    files: Vec<Option<SoundFile>>,
    written: u64,
    end: u64,
}

pub fn join(cut: Cut) -> Result<()> {
    cut.written.wait()?;
    cut.parts.iter().try_for_each(|part| part.wait())?;
    let first = cut.parts.first().ok_or_else(Error::empty)?;
    let start = (time_of(cut.start, cut.rate) - time_of(first.first, cut.rate)).max(0);
    let reader = open(first, start)?;
    let mut shot = reader.next_shot()?;
    let begin = time_of(first.first, cut.rate) + shot.as_ref().map_or(0, |shot| shot.time);
    let mut voices = Voices::open(&cut, begin)?;
    let sound = voices.is_wanted().then_some(cut.quality);
    let like = Reader::open_packed(&first.path)?;
    let joiner = Joiner::create(&cut.path, &like, sound)?;
    let mut reader = reader;
    for (number, part) in cut.parts.iter().enumerate() {
        if number > 0 {
            reader = open(part, 0)?;
            shot = reader.next_shot()?;
        }
        let later = time_of(part.first, cut.rate) - begin;
        while let Some(found) = shot {
            voices.write(&joiner, found.time + later)?;
            joiner.write_packed(&found, later)?;
            shot = reader.next_shot()?;
        }
    }
    voices.write(&joiner, i64::MAX)?;
    joiner.finish()?;
    voices.finish()
}

fn open(part: &Part, start: i64) -> Result<Reader> {
    let reader = Reader::open_packed(&part.path)?;
    reader.keep_packed_video()?;
    if start > 0 {
        reader.go_to(start)?;
    }
    Ok(reader)
}

impl Voices {
    fn open(cut: &Cut, begin: i64) -> Result<Self> {
        let playback = Playback::new(cut.chunks.clone(), place_of(begin));
        let files = playback.kinds().iter().map(|kind| {
            let is_heard = kind.is_app() || cut.heard.contains(kind);
            is_heard.then(|| SoundFile::create(&kind.beside(&cut.path), cut.quality)).transpose()
        });
        let files = files.collect::<Result<_>>()?;
        let end = place_of(time_of(cut.end, cut.rate) - begin);
        Ok(Self { playback, blend: Blend::default(), files, written: 0, end })
    }

    fn is_wanted(&self) -> bool {
        !self.files.is_empty()
    }

    fn write(&mut self, joiner: &Joiner, until: i64) -> Result<()> {
        let until = if until == i64::MAX { self.end } else { place_of(until).min(self.end) };
        while self.written < until {
            let wanted = BLOCK.min((self.end - self.written) as usize);
            let Some(sounds) = self.playback.next(wanted)? else {
                self.end = self.written;
                break;
            };
            let count = sounds.first().map_or(wanted, |(_, sound)| sound.len());
            for (file, (_, sound)) in self.files.iter().zip(&sounds) {
                if let Some(file) = file {
                    file.write(self.written, sound)?;
                }
            }
            joiner.write_sound(self.written, &self.blend.join(&sounds, count))?;
            self.written += count as u64;
        }
        Ok(())
    }

    fn finish(self) -> Result<()> {
        self.files.into_iter().flatten().try_for_each(SoundFile::finish)
    }
}

fn place_of(time: i64) -> u64 {
    (time.max(0) as u128 * u128::from(SOUND_PACE) / 10_000_000) as u64
}
