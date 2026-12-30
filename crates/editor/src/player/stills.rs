use super::kept::{Kept, Place};
use std::path::PathBuf;
use std::sync::Arc;
use std::time::{Duration, Instant};
use yncorkit_video::canvas::{Canvas, Shrinker, sheet};
use yncorkit_video::clock::SECOND;
use yncorkit_video::device::Device;
use yncorkit_video::reader::{Reader, Shot};
use yncorkit_video::{Picture, Result};

const AT_ONCE: usize = 6;
const FAR: i64 = 2 * SECOND;
const BEFORE: i64 = 12;
const PACE: Duration = Duration::from_millis(30);

#[derive(Clone)]
pub struct Target {
    pub path: Arc<PathBuf>,
    pub time: i64,
    pub length: i64,
}

struct Source {
    path: Arc<PathBuf>,
    reader: Reader,
    shrinker: Shrinker,
    place: Option<i64>,
    ready: Option<Shot>,
}

pub struct Stills {
    device: Device,
    room: (u32, u32),
    source: Option<Source>,
    kept: Kept,
    target: Option<Target>,
    is_hurried: bool,
    is_new: bool,
    shown: Option<i64>,
    shown_at: Instant,
}

impl Stills {
    pub fn new(device: Device, room: (u32, u32)) -> Self {
        Self {
            device,
            room,
            source: None,
            kept: Kept::default(),
            target: None,
            is_hurried: false,
            is_new: false,
            shown: None,
            shown_at: Instant::now(),
        }
    }

    pub fn look_for(&mut self, target: Target) {
        self.is_hurried = self.target.is_some();
        self.is_new = true;
        self.target = Some(target);
    }

    pub fn is_looking(&self) -> bool {
        self.target.is_some()
    }

    pub fn stop(&mut self) {
        self.target = None;
    }

    pub fn rest(&mut self) {
        self.source = None;
        self.kept = Kept::default();
    }

    pub fn step(&mut self, canvas: &mut Canvas) -> Result<Option<Picture>> {
        let Some(target) = self.target.clone() else {
            return Ok(None);
        };
        if let Some(found) = self.found(&target, canvas)? {
            return Ok(Some(found));
        }
        self.approach(&target)?;
        for number in 1..=AT_ONCE {
            let Some(shot) = self.next()? else {
                self.target = None;
                let last = self.kept.last(&target.path);
                return last.map(|(sheet, size)| canvas.copy(sheet, size)).transpose();
            };
            let place = place_of(&shot);
            let is_close = place.until > target.time - BEFORE * target.length;
            if is_close || number == AT_ONCE && self.is_hurried {
                self.keep(&target, &shot, place)?;
            }
            if place.until > target.time {
                return self.found(&Target { time: target.time.max(place.from), ..target }, canvas);
            }
        }
        self.near(&target, canvas)
    }

    fn found(&mut self, target: &Target, canvas: &mut Canvas) -> Result<Option<Picture>> {
        let Some((sheet, size)) = self.kept.at(&target.path, target.time) else {
            return Ok(None);
        };
        let picture = canvas.copy(sheet, size)?;
        self.target = None;
        self.showed(target.time);
        Ok(Some(picture))
    }

    fn near(&mut self, target: &Target, canvas: &mut Canvas) -> Result<Option<Picture>> {
        let place = self.source.as_ref().and_then(|source| source.place);
        let Some(place) = place.filter(|_| self.is_hurried && self.shown_at.elapsed() >= PACE) else {
            return Ok(None);
        };
        let far = |time: i64| time.abs_diff(target.time);
        if self.shown.is_some_and(|shown| far(shown) <= far(place)) {
            return Ok(None);
        }
        let Some((sheet, size)) = self.kept.at(&target.path, place) else {
            return Ok(None);
        };
        let picture = canvas.copy(sheet, size)?;
        self.showed(place);
        Ok(Some(picture))
    }

    fn showed(&mut self, time: i64) {
        self.shown = Some(time);
        self.shown_at = Instant::now();
    }

    fn approach(&mut self, target: &Target) -> Result<()> {
        if self.source.as_ref().is_none_or(|source| source.path != target.path) {
            self.source = None;
            self.shown = None;
            self.source = Some(Source::open(&target.path, &self.device, self.room)?);
        }
        if let Some(source) = &mut self.source {
            let is_ahead = |place: i64| place <= target.time && target.time - place < FAR;
            if self.is_new && !source.place.is_some_and(is_ahead) {
                source.ready = source.reader.first_shot_near(target.time)?;
            }
        }
        self.is_new = false;
        Ok(())
    }

    fn next(&mut self) -> Result<Option<Shot>> {
        let Some(source) = &mut self.source else {
            return Ok(None);
        };
        let shot = match source.ready.take() {
            Some(shot) => Some(shot),
            None => source.reader.next_shot()?,
        };
        source.place = shot.as_ref().map(|shot| shot.time);
        Ok(shot)
    }

    fn keep(&mut self, target: &Target, shot: &Shot, place: Place) -> Result<()> {
        let Some(source) = self.source.as_ref().filter(|_| self.kept.at(&target.path, place.from).is_none())
        else {
            return Ok(());
        };
        let sheet = match self.kept.unused(source.shrinker.size) {
            Some(sheet) => sheet,
            None => sheet(&self.device, source.shrinker.size, false)?,
        };
        source.shrinker.paint(shot, &sheet)?;
        self.kept.add(target.path.clone(), place, sheet, source.shrinker.size);
        Ok(())
    }
}

impl Source {
    fn open(path: &Arc<PathBuf>, device: &Device, room: (u32, u32)) -> Result<Self> {
        let reader = Reader::open(path, Some(device))?;
        reader.read_frames()?;
        let shrinker = Shrinker::new(&reader, device, room)?;
        Ok(Self { path: path.clone(), reader, shrinker, place: None, ready: None })
    }
}

fn place_of(shot: &Shot) -> Place {
    Place { from: shot.time, until: shot.time + shot.length().max(1) }
}
