use super::join::{Cut, join};
use super::part::{Part, needed};
use super::sound::Tape;
use super::turn::{Turn, close};
use super::{Done, Wish};
use crate::audio::Mixer;
use crate::feed::Feed;
use crate::job::Scene;
use crate::recorder::{Order, State};
use std::path::PathBuf;
use std::sync::Arc;
use std::sync::mpsc::{Receiver, TryRecvError};
use std::thread::{Builder, JoinHandle, sleep};
use std::time::Duration;
use yncorkit_video::clock::{Clock, SECOND, now};
use yncorkit_video::device::Device;
use yncorkit_video::media::MediaSession;
use yncorkit_video::room::is_full;
use yncorkit_video::types::{SOUND_PACE, Shape};
use yncorkit_video::writer::Writer;
use yncorkit_video::{Result, SoundKind};

const PART_SECONDS: u64 = 10;
const AHEAD_SECONDS: u64 = 2;

pub struct Reel {
    order: Order,
    seconds: u64,
    folder: PathBuf,
    scene: Scene,
    device: Device,
    shape: Shape,
    feed: Option<Feed>,
    parts: Vec<Arc<Part>>,
    turn: Option<Turn>,
    wants_turn: bool,
    mixer: Mixer,
    tape: Tape,
    clock: Clock,
    number: usize,
    next: u64,
    saving: Option<Saving>,
    threads: Vec<JoinHandle<()>>,
}

struct Saving {
    path: PathBuf,
    end: u64,
    done: Done,
}

impl Reel {
    pub fn new(
        order: Order,
        seconds: u32,
        folder: PathBuf,
        (scene, device, shape): (Scene, Device, Shape),
        writer: Writer,
    ) -> Result<Self> {
        let mixer = Mixer::open(&order.sound_kinds(), &order);
        let first = Arc::new(Part::new(folder.join("0.mp4"), 0));
        Ok(Self {
            seconds: seconds.into(),
            tape: Tape::new(folder.clone()),
            order,
            folder,
            scene,
            device,
            shape,
            feed: Some(Feed::start(writer)?),
            parts: vec![first],
            turn: None,
            wants_turn: false,
            mixer,
            clock: Clock::start(now()),
            number: 0,
            next: 0,
            saving: None,
            threads: Vec::new(),
        })
    }

    pub fn work(&mut self, wishes: &Receiver<Wish>) -> Result<State> {
        let mut checked = 0;
        loop {
            sleep(self.wait());
            match wishes.try_recv() {
                Ok(Wish::Save(path, done)) if self.saving.is_none() => {
                    self.saving = Some(Saving { path, end: self.next, done });
                    self.wants_turn = true;
                }
                Ok(Wish::Save(_, done)) => done(Err(windows::core::Error::empty())),
                Err(TryRecvError::Empty) => {}
                Ok(Wish::Stop) | Err(TryRecvError::Disconnected) => return Ok(State::Saved),
            }
            let position = self.clock.place(now());
            let frame = (position * i64::from(self.shape.rate) / SECOND) as u64;
            if frame >= self.next {
                self.draw(frame)?;
            }
            self.mixer.read(&self.clock);
            if let Some(taken) = self.mixer.take(position, false)
                && self.order.has_sound()
            {
                self.tape.write(taken)?;
            }
            self.save()?;
            if frame / u64::from(self.shape.rate) > checked {
                checked = frame / u64::from(self.shape.rate);
                if is_full(Some(&self.folder)) {
                    return Ok(State::DiskFull);
                }
            }
        }
    }

    fn wait(&self) -> Duration {
        let due = self.next as i64 * SECOND / i64::from(self.shape.rate);
        let left = (due - self.clock.place(now())).max(0);
        Duration::from_nanos(left as u64 * 100)
    }

    fn draw(&mut self, frame: u64) -> Result<()> {
        self.scene.update()?;
        self.change_part(frame)?;
        let first = self.parts.last().map_or(0, |part| part.first);
        let Some(feed) = &self.feed else {
            return Ok(());
        };
        match feed.writer.empty_frame()? {
            Some(sheet) => {
                self.scene.paint(&sheet)?;
                feed.write(sheet, frame - first)?;
                self.next = frame + 1;
            }
            None => sleep(Duration::from_millis(1)),
        }
        Ok(())
    }

    fn change_part(&mut self, frame: u64) -> Result<()> {
        let rate = u64::from(self.shape.rate);
        let passed = frame - self.parts.last().map_or(0, |part| part.first);
        self.wants_turn |= passed >= PART_SECONDS * rate;
        if self.turn.is_none() && passed >= (PART_SECONDS - AHEAD_SECONDS) * rate || self.wants_turn {
            self.prepare_turn()?;
        }
        if !self.wants_turn || passed == 0 || self.turn.as_ref().is_none_or(|turn| !turn.is_ready()) {
            return Ok(());
        }
        let Some(turn) = self.turn.take() else {
            return Ok(());
        };
        let (path, writer) = turn.take()?;
        self.wants_turn = false;
        self.threads.retain(|thread| !thread.is_finished());
        if let Some((old, part)) = self.feed.replace(Feed::start(writer)?).zip(self.parts.last()) {
            self.threads.push(close(old, part.clone())?);
        }
        self.parts.push(Arc::new(Part::new(path, frame)));
        self.forget(frame);
        Ok(())
    }

    fn prepare_turn(&mut self) -> Result<()> {
        if self.turn.is_none() {
            self.number += 1;
            let path = self.folder.join(format!("{}.mp4", self.number));
            self.turn = Some(Turn::prepare(path, &self.order, self.shape, &self.device)?);
        }
        Ok(())
    }

    fn forget(&mut self, frame: u64) {
        let end = self.saving.as_ref().map_or(frame, |saving| saving.end);
        let start = self.start_before(end);
        let unneeded = needed(&self.parts, |part| part.first, start);
        self.parts.drain(..unneeded);
        self.tape.turn(self.sound_place(start));
    }

    fn start_before(&self, end: u64) -> u64 {
        end.saturating_sub(self.seconds * u64::from(self.shape.rate))
    }

    fn sound_place(&self, frame: u64) -> u64 {
        frame * u64::from(SOUND_PACE) / u64::from(self.shape.rate)
    }

    fn save(&mut self) -> Result<()> {
        let is_ready = self.saving.as_ref().is_some_and(|saving| {
            let has_picture = self.parts.last().is_some_and(|part| part.first >= saving.end);
            has_picture && (!self.order.has_sound() || self.tape.end() >= self.sound_place(saving.end))
        });
        if !is_ready {
            return Ok(());
        }
        let Some(Saving { path, end, done }) = self.saving.take() else {
            return Ok(());
        };
        let start = self.start_before(end);
        self.tape.turn(self.sound_place(start));
        let mut parts = self.parts.clone();
        let stop = parts.pop().map_or(end, |current| current.first);
        let cut = Cut {
            parts,
            chunks: self.tape.chunks(),
            written: self.tape.written()?,
            heard: SoundKind::ALL.into_iter().filter(|kind| self.mixer.was_open(*kind)).collect(),
            start,
            end: stop,
            rate: self.shape.rate,
            quality: self.order.quality,
            path,
        };
        self.threads.push(Builder::new().name("replay-save".to_owned()).spawn(move || {
            done(MediaSession::open().and_then(|_session| join(cut)));
        })?);
        Ok(())
    }
}

impl Drop for Reel {
    fn drop(&mut self) {
        if let Some(Saving { done, .. }) = self.saving.take() {
            done(Err(windows::core::Error::empty()));
        }
        if let Some((feed, part)) = self.feed.take().zip(self.parts.last()) {
            self.threads.extend(close(feed, part.clone()));
        }
        if let Some((path, writer)) = self.turn.take().and_then(|turn| turn.take().ok()) {
            drop(writer);
            drop(Part::new(path, 0));
        }
        for thread in self.threads.drain(..) {
            let _ = thread.join();
        }
    }
}
