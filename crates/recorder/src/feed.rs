use crate::steady::hurry;
use std::sync::mpsc::{Receiver, Sender, channel};
use std::sync::{Arc, OnceLock};
use std::thread::{Builder, JoinHandle};
use windows::core::Error;
use yncorkit_video::Result;
use yncorkit_video::media::MediaSession;
use yncorkit_video::writer::{Frame, Writer};

type Numbered = (Frame, u64);

pub struct Feed {
    pub writer: Arc<Writer>,
    frames: Sender<Numbered>,
    problem: Arc<OnceLock<Error>>,
    thread: JoinHandle<Result<()>>,
}

impl Feed {
    pub fn start(writer: Writer) -> Result<Self> {
        let (frames, received) = channel();
        let writer = Arc::new(writer);
        let problem = Arc::new(OnceLock::new());
        let (target, known) = (writer.clone(), problem.clone());
        let thread = Builder::new().name("video-frames".to_owned()).spawn(move || {
            hurry();
            let written = MediaSession::open().and_then(|_session| write_all(&target, &received));
            if let Err(error) = &written {
                let _ = known.set(error.clone());
            }
            written
        })?;
        Ok(Self { writer, frames, problem, thread })
    }

    pub fn write(&self, frame: Frame, number: u64) -> Result<()> {
        let is_taken = self.frames.send((frame, number)).is_ok();
        match self.problem.get() {
            Some(problem) => Err(problem.clone()),
            None if is_taken => Ok(()),
            None => Err(Error::empty()),
        }
    }

    pub fn finish(self) -> Result<()> {
        drop(self.frames);
        self.thread.join().unwrap_or_else(|_| Err(Error::empty()))
    }
}

fn write_all(writer: &Writer, frames: &Receiver<Numbered>) -> Result<()> {
    for (frame, number) in frames {
        writer.write_frame(&frame, number)?;
    }
    writer.finish()
}
