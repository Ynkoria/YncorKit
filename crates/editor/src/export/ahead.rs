use std::sync::mpsc::{Receiver, SyncSender, sync_channel};
use std::thread::{Builder, JoinHandle};
use yncorkit_video::Result;
use yncorkit_video::media::MediaSession;
use yncorkit_video::reader::{Reader, Shot};

const AHEAD: usize = 4;

pub struct Ahead {
    shots: Option<Receiver<Result<Shot>>>,
    thread: Option<JoinHandle<()>>,
}

impl Ahead {
    pub fn start(reader: Reader, time: i64) -> Result<Self> {
        let (sender, shots) = sync_channel(AHEAD);
        let work = Builder::new().name("export-read".to_owned());
        let thread = work.spawn(move || {
            if let Err(error) = MediaSession::open().and_then(|_session| read_all(&reader, time, &sender)) {
                let _ = sender.send(Err(error));
            }
        })?;
        Ok(Self { shots: Some(shots), thread: Some(thread) })
    }

    pub fn next(&self) -> Result<Option<Shot>> {
        self.shots.as_ref().and_then(|shots| shots.recv().ok()).transpose()
    }
}

impl Drop for Ahead {
    fn drop(&mut self) {
        self.shots = None;
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
    }
}

fn read_all(reader: &Reader, time: i64, shots: &SyncSender<Result<Shot>>) -> Result<()> {
    let mut next = reader.first_shot_near(time)?;
    while let Some(shot) = next {
        if shots.send(Ok(shot)).is_err() {
            break;
        }
        next = reader.next_shot()?;
    }
    Ok(())
}
