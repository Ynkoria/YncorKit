use super::ring::Ring;
use super::source::{Source, Speaker};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread;
use std::time::{Duration, Instant};
use windows::Win32::System::Com::{COINIT_MULTITHREADED, CoInitializeEx, CoUninitialize};
use windows::core::Result;

const SILENCE: Duration = Duration::from_millis(2500);
const LOOK: Duration = Duration::from_millis(400);
const SPEAKER_LOOK: Duration = Duration::from_secs(2);
const SETTLE: Duration = Duration::from_millis(300);
const LONGEST_WAIT: u32 = 200;

pub struct Ear {
    ring: Arc<Ring>,
    is_done: Arc<AtomicBool>,
    thread: Option<thread::Thread>,
}

impl Ear {
    pub fn open(heard: impl Fn() + Send + 'static) -> Self {
        let (ring, is_done) = (Arc::<Ring>::default(), Arc::<AtomicBool>::default());
        let (sound, end) = (ring.clone(), is_done.clone());
        let work = thread::Builder::new().name("music".to_owned()).spawn(move || {
            let is_ready = unsafe { CoInitializeEx(None, COINIT_MULTITHREADED) }.is_ok();
            while !end.load(Ordering::Relaxed) {
                if listen(&sound, &end, &heard).is_err() {
                    thread::park_timeout(SETTLE);
                }
            }
            if is_ready {
                unsafe { CoUninitialize() };
            }
        });
        Self { ring, is_done, thread: work.ok().map(|work| work.thread().clone()) }
    }

    pub fn ring(&self) -> &Ring {
        &self.ring
    }
}

impl Drop for Ear {
    fn drop(&mut self) {
        self.is_done.store(true, Ordering::Relaxed);
        if let Some(thread) = &self.thread {
            thread.unpark();
        }
    }
}

fn listen(ring: &Ring, is_done: &AtomicBool, heard: &impl Fn()) -> Result<()> {
    let speaker = Speaker::current()?;
    wait_for_sound(&speaker, is_done)?;
    if is_done.load(Ordering::Relaxed) || !speaker.is_same(&Speaker::current()?) {
        return Ok(());
    }
    let source = Source::open(&speaker, ring)?;
    heard();
    let (mut last_heard, mut last_look) = (Instant::now(), Instant::now());
    while !is_done.load(Ordering::Relaxed) && last_heard.elapsed() < SILENCE {
        source.wait(LONGEST_WAIT);
        if source.read(ring)? {
            last_heard = Instant::now();
        }
        if last_look.elapsed() > SPEAKER_LOOK {
            last_look = Instant::now();
            if !speaker.is_same(&Speaker::current()?) {
                break;
            }
        }
    }
    ring.forget();
    Ok(())
}

fn wait_for_sound(speaker: &Speaker, is_done: &AtomicBool) -> Result<()> {
    let meter = speaker.meter()?;
    let mut last_look = Instant::now();
    while !is_done.load(Ordering::Relaxed) && unsafe { meter.GetPeakValue() }? <= 0. {
        thread::park_timeout(LOOK);
        if last_look.elapsed() > SPEAKER_LOOK {
            last_look = Instant::now();
            if !speaker.is_same(&Speaker::current()?) {
                break;
            }
        }
    }
    Ok(())
}
