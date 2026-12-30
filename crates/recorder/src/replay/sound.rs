use super::desk::{Desk, Written};
use super::part::needed;
use crate::audio::{Sound, Taken};
use std::fs::{self, File};
use std::io::{self, BufReader, Read};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering::Relaxed};
use yncorkit_video::SoundKind;
use yncorkit_video::writer::Pair;

const PAIR: usize = 4;

pub struct Chunk {
    pub place: u64,
    pub files: Vec<(SoundKind, PathBuf)>,
    count: AtomicU64,
}

pub struct Tape {
    folder: PathBuf,
    desk: Desk,
    chunks: Vec<Arc<Chunk>>,
    is_open: bool,
    number: usize,
    end: u64,
}

impl Drop for Chunk {
    fn drop(&mut self) {
        for (_, path) in &self.files {
            let _ = fs::remove_file(path);
        }
    }
}

impl Tape {
    pub fn new(folder: PathBuf) -> Self {
        Self { folder, chunks: Vec::new(), desk: Desk::new(), is_open: false, number: 0, end: 0 }
    }

    pub fn end(&self) -> u64 {
        self.end
    }

    pub fn write(&mut self, taken: Taken) -> io::Result<()> {
        let kinds = taken.parts.iter().map(|(kind, _)| kind);
        let known = self.chunks.last().filter(|chunk| kinds.eq(chunk.files.iter().map(|(kind, _)| kind)));
        if !self.is_open || known.is_none() {
            self.start(&taken)?;
        }
        if let Some(chunk) = self.chunks.last() {
            chunk.count.fetch_add(taken.count as u64, Relaxed);
        }
        self.end = taken.place + taken.count as u64;
        self.desk.write(taken.parts.into_iter().map(|(_, sound)| sound).collect())
    }

    fn start(&mut self, taken: &Taken) -> io::Result<()> {
        let files = taken.parts.iter().map(|(kind, _)| {
            (*kind, self.folder.join(format!("{} {}.pcm", self.number, kind.name())))
        });
        let files: Vec<_> = files.collect();
        self.desk.open(files.iter().map(|(_, path)| path.clone()).collect())?;
        self.is_open = true;
        self.chunks.push(Arc::new(Chunk { place: taken.place, files, count: AtomicU64::new(0) }));
        self.number += 1;
        Ok(())
    }

    pub fn turn(&mut self, start: u64) {
        self.is_open = false;
        let unneeded = needed(&self.chunks, |chunk| chunk.place, start);
        self.chunks.drain(..unneeded);
    }

    pub fn written(&mut self) -> io::Result<Written> {
        self.desk.written()
    }

    pub fn chunks(&self) -> Vec<Arc<Chunk>> {
        self.chunks.clone()
    }
}

struct Current {
    _chunk: Arc<Chunk>,
    files: Vec<(SoundKind, BufReader<File>)>,
    left: usize,
}

pub struct Playback {
    kinds: Vec<SoundKind>,
    chunks: std::vec::IntoIter<Arc<Chunk>>,
    current: Option<Current>,
    skipped: u64,
}

impl Playback {
    pub fn new(chunks: Vec<Arc<Chunk>>, start: u64) -> Self {
        let mut kinds = Vec::new();
        for (kind, _) in chunks.iter().flat_map(|chunk| &chunk.files) {
            if !kinds.contains(kind) {
                kinds.push(*kind);
            }
        }
        let skipped = start.saturating_sub(chunks.first().map_or(0, |chunk| chunk.place));
        Self { kinds, chunks: chunks.into_iter(), current: None, skipped }
    }

    pub fn kinds(&self) -> &[SoundKind] {
        &self.kinds
    }

    pub fn next(&mut self, count: usize) -> io::Result<Option<Vec<Sound>>> {
        loop {
            if self.current.is_none() && !self.open_next()? {
                return Ok(None);
            }
            let Some(Current { files, left, .. }) = &mut self.current else {
                return Ok(None);
            };
            if *left == 0 {
                self.current = None;
                continue;
            }
            let count = count.min(*left);
            *left -= count;
            let sounds = self.kinds.iter().map(|kind| {
                let file = files.iter_mut().find(|(known, _)| known == kind);
                let mut sound = file.map_or(Ok(Vec::new()), |(_, file)| read(file, count))?;
                sound.resize(count, [0; 2]);
                Ok((*kind, sound))
            });
            return sounds.collect::<io::Result<_>>().map(Some);
        }
    }

    fn open_next(&mut self) -> io::Result<bool> {
        let Some(chunk) = self.chunks.next() else {
            return Ok(false);
        };
        let skipped = std::mem::take(&mut self.skipped);
        let files = chunk.files.iter().map(|(kind, path)| Ok((*kind, open(path, skipped)?)));
        let files = files.collect::<io::Result<_>>()?;
        let left = chunk.count.load(Relaxed).saturating_sub(skipped) as usize;
        self.current = Some(Current { _chunk: chunk, files, left });
        Ok(true)
    }
}

fn open(path: &Path, skipped: u64) -> io::Result<BufReader<File>> {
    let mut file = BufReader::new(File::open(path)?);
    io::copy(&mut file.by_ref().take(skipped * PAIR as u64), &mut io::sink())?;
    Ok(file)
}

fn read(file: &mut impl Read, count: usize) -> io::Result<Vec<Pair>> {
    let mut bytes = Vec::with_capacity(count * PAIR);
    file.take((count * PAIR) as u64).read_to_end(&mut bytes)?;
    let pairs = bytes.as_chunks::<PAIR>().0.iter();
    let pairs = pairs.map(|&[a, b, c, d]| [i16::from_le_bytes([a, b]), i16::from_le_bytes([c, d])]);
    Ok(pairs.collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn taken(place: u64) -> Taken {
        let sound = (0..10).map(|number| [(place + number) as i16; 2]).collect();
        Taken { place, count: 10, parts: vec![(SoundKind::Computer, sound)] }
    }

    #[test]
    fn old_sound_is_forgotten_and_the_rest_goes_on() {
        let folder = std::env::temp_dir().join(format!("yncorkit-tape-{}", std::process::id()));
        assert!(fs::create_dir_all(&folder).is_ok());
        let mut tape = Tape::new(folder.clone());
        for place in [0, 10, 20, 30] {
            assert!(tape.write(taken(place)).is_ok());
            assert!(tape.written().is_ok_and(|written| written.wait().is_ok()));
            tape.turn(12);
        }
        assert_eq!((tape.end(), tape.chunks().len()), (40, 3));
        assert!(tape.written().is_ok_and(|written| written.wait().is_ok()));
        let mut playback = Playback::new(tape.chunks(), 12);
        let mut found = Vec::new();
        while let Ok(Some(sounds)) = playback.next(7) {
            found.extend(sounds[0].1.iter().map(|pair| pair[0]));
        }
        assert_eq!(found, (12..40).collect::<Vec<_>>());
        drop((playback, tape));
        assert!(fs::read_dir(&folder).is_ok_and(|mut files| files.next().is_none()));
        let _ = fs::remove_dir_all(&folder);
    }

    #[test]
    fn an_app_that_joins_later_is_silent_before() {
        let folder = std::env::temp_dir().join(format!("yncorkit-apps-{}", std::process::id()));
        assert!(fs::create_dir_all(&folder).is_ok());
        let mut tape = Tape::new(folder.clone());
        let app = SoundKind::app("Discord");
        assert!(tape.write(Taken { place: 0, count: 4, parts: Vec::new() }).is_ok());
        assert!(tape.write(Taken { place: 4, count: 2, parts: vec![(app, vec![[7; 2]; 2])] }).is_ok());
        assert_eq!((tape.end(), tape.chunks().len()), (6, 2));
        assert!(tape.written().is_ok_and(|written| written.wait().is_ok()));
        let mut playback = Playback::new(tape.chunks(), 1);
        let mut found = Vec::new();
        while let Ok(Some(sounds)) = playback.next(5) {
            found.extend(sounds[0].1.iter().map(|pair| pair[0]));
        }
        assert_eq!((playback.kinds(), found), (&[app][..], vec![0, 0, 0, 7, 7]));
        drop((playback, tape));
        let _ = fs::remove_dir_all(&folder);
    }
}
