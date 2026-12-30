use std::path::PathBuf;
use std::sync::mpsc::{Receiver, Sender, channel};
use std::thread::{Builder, JoinHandle};
use windows::core::Error;
use yncorkit_video::media::MediaSession;
use yncorkit_video::sound_file::SoundFile;
use yncorkit_video::types::SOUND_PACE;
use yncorkit_video::writer::Pair;
use yncorkit_video::{Quality, Result, SoundKind};

const BLOCK: u64 = SOUND_PACE as u64;

type Sound = (u64, Vec<Pair>);

pub struct Separate {
    pub kind: SoundKind,
    pub path: PathBuf,
    sounds: Sender<Sound>,
    thread: JoinHandle<Result<()>>,
}

impl Separate {
    pub fn create(kind: SoundKind, path: PathBuf, quality: Quality) -> Result<Self> {
        let (sounds, received) = channel();
        let target = path.clone();
        let thread = Builder::new().name("sound-file".to_owned()).spawn(move || {
            let _session = MediaSession::open()?;
            let file = SoundFile::create(&target, quality)?;
            write_all(&file, &received)?;
            file.finish()
        })?;
        Ok(Self { kind, path, sounds, thread })
    }

    pub fn write(&self, place: u64, sound: Vec<Pair>) {
        let _ = self.sounds.send((place, sound));
    }

    pub fn finish(self) -> Result<()> {
        drop(self.sounds);
        self.thread.join().unwrap_or_else(|_| Err(Error::empty()))
    }
}

fn write_all(file: &SoundFile, sounds: &Receiver<Sound>) -> Result<()> {
    let mut written = 0;
    for (place, sound) in sounds {
        while written < place {
            let count = (place - written).min(BLOCK);
            file.write(written, &vec![[0; 2]; count as usize])?;
            written += count;
        }
        file.write(place, &sound)?;
        written = place + sound.len() as u64;
    }
    Ok(())
}
