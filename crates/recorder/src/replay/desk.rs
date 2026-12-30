use std::fs::File;
use std::io::{self, Write};
use std::path::PathBuf;
use std::sync::mpsc::{Receiver, Sender, channel};
use std::thread::{Builder, JoinHandle};
use yncorkit_video::writer::Pair;

enum Note {
    Open(Vec<PathBuf>),
    Write(Vec<Vec<Pair>>),
    Tell(Sender<()>),
}

pub struct Desk {
    notes: Option<Sender<Note>>,
    thread: Option<JoinHandle<io::Result<()>>>,
}

pub struct Written(Receiver<()>);

impl Written {
    pub fn wait(&self) -> io::Result<()> {
        self.0.recv().map_err(io::Error::other)
    }
}

impl Desk {
    pub fn new() -> Self {
        Self { notes: None, thread: None }
    }

    pub fn open(&mut self, paths: Vec<PathBuf>) -> io::Result<()> {
        self.send(Note::Open(paths))
    }

    pub fn write(&mut self, sounds: Vec<Vec<Pair>>) -> io::Result<()> {
        self.send(Note::Write(sounds))
    }

    pub fn written(&mut self) -> io::Result<Written> {
        let (teller, told) = channel();
        self.send(Note::Tell(teller))?;
        Ok(Written(told))
    }

    fn send(&mut self, note: Note) -> io::Result<()> {
        let notes = match &self.notes {
            Some(notes) => notes,
            None => {
                let (sender, notes) = channel();
                let work = Builder::new().name("replay-sound".to_owned());
                self.thread = Some(work.spawn(move || follow(&notes))?);
                self.notes.insert(sender)
            }
        };
        notes.send(note).map_err(|_| io::ErrorKind::BrokenPipe.into())
    }
}

impl Drop for Desk {
    fn drop(&mut self) {
        self.notes = None;
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
    }
}

fn follow(notes: &Receiver<Note>) -> io::Result<()> {
    let mut files = Vec::new();
    for note in notes {
        match note {
            Note::Open(paths) => files = paths.iter().map(File::create).collect::<io::Result<_>>()?,
            Note::Write(sounds) => {
                for (file, sound) in files.iter_mut().zip(&sounds) {
                    let bytes: Vec<u8> =
                        sound.iter().flatten().flat_map(|side| side.to_le_bytes()).collect();
                    file.write_all(&bytes)?;
                }
            }
            Note::Tell(teller) => {
                let _ = teller.send(());
            }
        }
    }
    Ok(())
}
