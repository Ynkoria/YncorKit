use yncorkit_video::clock::{Clock, SECOND, now};
use yncorkit_video::order_of_choice;
use yncorkit_video::device::{Device, output_at};
use yncorkit_video::media::MediaSession;
use yncorkit_video::painter::{Painter, VIDEO};
use crate::feed::Feed;
use crate::screen::{Duplication, View, WindowCapture};
use yncorkit_video::types::Shape;
use yncorkit_video::writer::{Packing, Writer};
use yncorkit_video::room::is_full;
use yncorkit_video::{Codec, Result, fit};
use std::path::Path;
use std::sync::atomic::Ordering::Relaxed;
use std::sync::mpsc::Sender;
use std::thread::sleep;
use std::time::Duration;
use crate::recorder::{Order, Shared, State};
use windows::Win32::Media::MediaFoundation::MF_E_TOPO_CODEC_NOT_FOUND;

mod clicks;
mod inset;
mod scene;
mod separate;
mod sounds;
mod texture;

pub use scene::Scene;
use sounds::Sounds;

const FIRST_WAIT: u32 = 100;
const FIRST_TRIES: usize = 10;
const BREAK: Duration = Duration::from_millis(20);
const ROOM_CHECK: i64 = SECOND;

pub struct Opened {
    pub codec: Codec,
    pub has_microphone: bool,
    pub has_only_app: bool,
}

pub type Started = Result<Opened>;

pub struct Job<'a> {
    shared: &'a Shared,
    scene: Scene,
    feed: Feed,
    sounds: Sounds,
    clock: Clock,
    rate: i64,
    next: i64,
}

impl<'a> Job<'a> {
    pub fn run(order: &Order, shared: &'a Shared, sender: Sender<Started>) -> State {
        let session = MediaSession::open();
        let job = session.as_ref().map_err(Clone::clone).and_then(|_| Self::prepare(order, shared));
        let mut job = match job {
            Ok((job, codec)) => {
                let (has_microphone, has_only_app) =
                    (job.sounds.has_microphone(), job.sounds.has_only_app());
                let _ = sender.send(Ok(Opened { codec, has_microphone, has_only_app }));
                job
            }
            Err(error) => {
                let text = error.to_string();
                let _ = sender.send(Err(error));
                return State::Failed(text);
            }
        };
        let worked = job.work(order);
        match (worked, job.finish()) {
            (Ok(state), Ok(())) => state,
            (Err(error), _) | (_, Err(error)) => State::Failed(error.to_string()),
        }
    }

    fn prepare(order: &Order, shared: &'a Shared) -> Result<(Self, Codec)> {
        let (scene, device, shape) = open_scene(order)?;
        let sounds = Sounds::open(order)?;
        let (writer, codec) =
            open_writer(&order.path, order, shape, sounds.is_wanted(), true, &device)?;
        let clock = Clock::start(now());
        let rate = i64::from(order.rate);
        let feed = Feed::start(writer)?;
        Ok((Self { shared, scene, feed, sounds, clock, rate, next: 0 }, codec))
    }

    fn work(&mut self, order: &Order) -> Result<State> {
        let mut check_at = 0;
        while !self.shared.stop.load(Relaxed) {
            if self.scene.is_closed() {
                return Ok(State::WindowClosed);
            }
            if self.rest() {
                continue;
            }
            let position = self.clock.place(now());
            self.shared.position.store(position, Relaxed);
            let number = position * self.rate / SECOND;
            if number >= self.next {
                self.draw(number)?;
            }
            self.sounds.read(&self.clock);
            self.sounds.write(&self.feed.writer, position, false)?;
            self.sounds.show_levels(&self.shared.levels);
            if position >= check_at {
                check_at = position + ROOM_CHECK;
                if is_full(order.path.parent()) {
                    return Ok(State::DiskFull);
                }
            }
            self.wait();
        }
        Ok(State::Saved)
    }

    fn rest(&mut self) -> bool {
        let wanted = self.shared.pause.load(Relaxed);
        match (wanted, self.clock.is_paused()) {
            (true, false) => self.clock.pause(now()),
            (false, true) => self.clock.resume(now()),
            _ => {}
        }
        if wanted {
            self.sounds.read(&self.clock);
            sleep(BREAK);
        }
        wanted
    }

    fn draw(&mut self, number: i64) -> Result<()> {
        self.scene.update()?;
        match self.feed.writer.empty_frame()? {
            Some(frame) => {
                self.scene.paint(&frame)?;
                self.feed.write(frame, number as u64)?;
                self.shared.skipped.fetch_add((number - self.next) as u64, Relaxed);
                self.next = number + 1;
            }
            None => sleep(Duration::from_millis(1)),
        }
        Ok(())
    }

    fn wait(&self) {
        let left = self.next * SECOND / self.rate - self.clock.place(now());
        if left > 0 {
            sleep(Duration::from_nanos(left as u64 * 100));
        }
    }

    fn finish(mut self) -> Result<()> {
        let end = self.next.max(1) * SECOND / self.rate;
        self.sounds.read(&self.clock);
        let written = self.sounds.write(&self.feed.writer, end, true);
        self.feed.finish().and(written).and(self.sounds.finish())
    }
}

pub fn open_scene(order: &Order) -> Result<(Scene, Device, Shape)> {
    let (adapter, output) = output_at(order.area.left, order.area.top)?;
    let device = Device::on(&adapter)?;
    let mut view = match order.window {
        Some(window) => View::Window(WindowCapture::start(window, device.clone(), order.pointer)?),
        None => View::Screen(Duplication::start(output, device.clone())?, order.area),
    };
    for _ in 0..FIRST_TRIES {
        view.update(FIRST_WAIT)?;
        if view.picture().is_some() {
            break;
        }
        if order.window.is_some() {
            sleep(Duration::from_millis(FIRST_WAIT.into()));
        }
    }
    let (across, down) = view.size();
    let (width, height) = fit(across, down, order.level);
    let shape = Shape { width, height, rate: order.rate };
    let painter = Painter::new(&device, (width, height), VIDEO)?;
    Ok((Scene::new(view, painter, device.clone(), order, shape), device, shape))
}

pub fn open_writer(
    path: &Path,
    order: &Order,
    shape: Shape,
    has_sound: bool,
    is_live: bool,
    device: &Device,
) -> Result<(Writer, Codec)> {
    let mut problem = MF_E_TOPO_CODEC_NOT_FOUND.into();
    for codec in order_of_choice(order.codec) {
        let (quality, bits) = (order.quality, order.bits);
        let packing = Packing { codec, quality, bits, shape, has_sound, is_live };
        match Writer::create(path, &packing, device) {
            Ok(writer) => return Ok((writer, codec)),
            Err(error) => problem = error,
        }
    }
    Err(problem)
}
