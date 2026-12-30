use crate::job::{open_scene, open_writer};
use crate::recorder::{Order, State};
use crate::steady::Steady;
use std::path::PathBuf;
use std::sync::mpsc::{Receiver, Sender, channel};
use std::sync::{Arc, Mutex, PoisonError};
use std::thread::{Builder, JoinHandle};
use windows::core::Error;
use yncorkit_video::Result;
use yncorkit_video::media::MediaSession;

mod desk;
mod join;
mod part;
mod reel;
mod sound;
mod turn;

use reel::Reel;

pub type Done = Box<dyn FnOnce(Result<()>) + Send>;

pub enum Wish {
    Save(PathBuf, Done),
    Stop,
}

pub struct Replay {
    wishes: Sender<Wish>,
    state: Arc<Mutex<State>>,
    thread: Option<JoinHandle<()>>,
}

impl Replay {
    pub fn start(order: Order, seconds: u32, folder: PathBuf) -> Result<Self> {
        let (wishes, received) = channel();
        let (sender, opened) = channel();
        let state = Arc::new(Mutex::new(State::Running));
        let known = state.clone();
        let thread = Builder::new().name("replay".to_owned()).spawn(move || {
            let _steady = Steady::start();
            let ended = run(&order, seconds, folder, &received, &sender);
            *known.lock().unwrap_or_else(PoisonError::into_inner) = ended;
        })?;
        opened.recv().map_err(|_| Error::empty())??;
        Ok(Self { wishes, state, thread: Some(thread) })
    }

    pub fn save(&self, path: PathBuf, done: impl FnOnce(Result<()>) + Send + 'static) {
        if let Err(refused) = self.wishes.send(Wish::Save(path, Box::new(done)))
            && let Wish::Save(_, done) = refused.0
        {
            done(Err(Error::empty()));
        }
    }

    pub fn state(&self) -> State {
        self.state.lock().unwrap_or_else(PoisonError::into_inner).clone()
    }
}

impl Drop for Replay {
    fn drop(&mut self) {
        let _ = self.wishes.send(Wish::Stop);
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
    }
}

fn run(
    order: &Order,
    seconds: u32,
    folder: PathBuf,
    wishes: &Receiver<Wish>,
    opened: &Sender<Result<()>>,
) -> State {
    let session = MediaSession::open();
    let reel = session.as_ref().map_err(Clone::clone).and_then(|_| {
        let (scene, device, shape) = open_scene(order)?;
        let first = folder.join("0.mp4");
        let (writer, codec) = open_writer(&first, order, shape, false, false, &device)?;
        let order = Order { codec: Some(codec), ..order.clone() };
        Reel::new(order, seconds, folder, (scene, device, shape), writer)
    });
    let worked = match reel {
        Ok(mut reel) => {
            let _ = opened.send(Ok(()));
            reel.work(wishes)
        }
        Err(error) => {
            let _ = opened.send(Err(error.clone()));
            Err(error)
        }
    };
    worked.unwrap_or_else(|error| State::Failed(error.to_string()))
}
