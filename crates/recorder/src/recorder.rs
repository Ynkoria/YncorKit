use yncorkit_video::clock::SECOND;
use yncorkit_video::{Area, Codec, Level, Quality, Result, SoundKind};
use crate::camera::CameraOrder;
use crate::job::{Job, Opened};
use crate::steady::Steady;
use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, AtomicI64, AtomicU32, AtomicU64, Ordering::Relaxed};
use std::sync::{Arc, Mutex, PoisonError, mpsc};
use std::thread::{Builder, JoinHandle};
use std::time::Duration;
use windows::core::Error;

const LOUDEST: f32 = 32_768.;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct AppLevel {
    pub name: String,
    pub is_on: bool,
    pub volume: u32,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Order {
    pub path: PathBuf,
    pub area: Area,
    pub window: Option<isize>,
    pub level: Level,
    pub rate: u32,
    pub quality: Quality,
    pub bits: Option<u32>,
    pub codec: Option<Codec>,
    pub sound: bool,
    pub app: Option<u32>,
    pub apps: Option<Vec<AppLevel>>,
    pub microphone: bool,
    pub microphone_device: Option<String>,
    pub computer_volume: u32,
    pub microphone_volume: u32,
    pub pointer: bool,
    pub clicks: bool,
    pub camera: Option<CameraOrder>,
}

impl Order {
    pub fn has_sound(&self) -> bool {
        self.sound || self.microphone
    }

    pub(crate) fn sound_kinds(&self) -> Vec<SoundKind> {
        let wanted = [(SoundKind::Computer, self.sound), (SoundKind::Microphone, self.microphone)];
        wanted.into_iter().filter(|(_, is_wanted)| *is_wanted).map(|(kind, _)| kind).collect()
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum State {
    Running,
    Saved,
    DiskFull,
    WindowClosed,
    Failed(String),
}

pub(crate) struct Shared {
    pub stop: AtomicBool,
    pub pause: AtomicBool,
    pub position: AtomicI64,
    pub skipped: AtomicU64,
    pub levels: [AtomicU32; 2],
    state: Mutex<State>,
}

pub struct Recorder {
    shared: Arc<Shared>,
    thread: Option<JoinHandle<()>>,
    pub codec: Codec,
    pub has_microphone: bool,
    pub has_only_app: bool,
}

impl Recorder {
    pub fn start(order: Order) -> Result<Self> {
        let shared = Arc::new(Shared {
            stop: AtomicBool::new(false),
            pause: AtomicBool::new(false),
            position: AtomicI64::new(0),
            skipped: AtomicU64::new(0),
            levels: Default::default(),
            state: Mutex::new(State::Running),
        });
        let (sender, receiver) = mpsc::channel();
        let known = shared.clone();
        let thread = Builder::new().name("recorder".to_owned()).spawn(move || {
            let _steady = Steady::start();
            let state = Job::run(&order, &known, sender);
            *known.state.lock().unwrap_or_else(PoisonError::into_inner) = state;
        })?;
        let Opened { codec, has_microphone, has_only_app } = receiver.recv().map_err(|_| Error::empty())??;
        Ok(Self { shared, thread: Some(thread), codec, has_microphone, has_only_app })
    }

    pub fn state(&self) -> State {
        self.shared.state.lock().unwrap_or_else(PoisonError::into_inner).clone()
    }

    pub fn position(&self) -> Duration {
        let position = self.shared.position.load(Relaxed).max(0) as u64;
        Duration::from_micros(position / (SECOND as u64 / 1_000_000))
    }

    pub fn skipped(&self) -> u64 {
        self.shared.skipped.load(Relaxed)
    }

    pub fn level(&self, kind: SoundKind) -> f32 {
        self.shared.levels[level_place(kind)].load(Relaxed) as f32 / LOUDEST
    }

    pub fn is_paused(&self) -> bool {
        self.shared.pause.load(Relaxed)
    }

    pub fn pause(&self, pause: bool) {
        self.shared.pause.store(pause, Relaxed);
    }

    pub fn stop(mut self) -> State {
        self.end();
        self.state()
    }

    fn end(&mut self) {
        self.shared.stop.store(true, Relaxed);
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
    }
}

pub(crate) fn level_place(kind: SoundKind) -> usize {
    usize::from(kind == SoundKind::Microphone)
}

impl Drop for Recorder {
    fn drop(&mut self) {
        self.end();
    }
}
