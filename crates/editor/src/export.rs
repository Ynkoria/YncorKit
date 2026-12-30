mod ahead;
mod frames;
mod parts;
mod quick;
mod stretch;
mod voice;

use yncorkit_video::order_of_choice;
use yncorkit_video::device::Device;
use yncorkit_video::media::MediaSession;
use yncorkit_video::painter::{Painter, VIDEO};
use yncorkit_video::reader::{Reader, ticks};
use yncorkit_video::room::is_full;
use yncorkit_video::types::Shape;
use yncorkit_video::writer::{Frame, Packing, Writer};
use yncorkit_video::{Codec, Level, Quality, Result, clock_of, fit};
use crate::Film;
use frames::{Frames, cropped};
use std::path::PathBuf;
use std::thread::sleep;
use std::time::Duration;
use quick::copy_most;
use voice::Sounds;
use windows::Win32::Foundation::ERROR_DISK_FULL;
use windows::Win32::Media::MediaFoundation::MF_E_TOPO_CODEC_NOT_FOUND;
use windows::core::Error;

const WAIT: Duration = Duration::from_millis(1);
const MOST_WAITS: usize = 10_000;

#[derive(Clone, Debug)]
pub struct Wish {
    pub path: PathBuf,
    pub level: Level,
    pub rate: u32,
    pub quality: Quality,
    pub codec: Option<Codec>,
}

struct Export<'a> {
    wish: &'a Wish,
    film: &'a Film,
    device: &'a Device,
    painter: Painter,
    writer: Writer,
    shape: Shape,
    frames: u64,
    sounds: Sounds,
}

pub fn export(film: &Film, wish: &Wish, mut progress: impl FnMut(f32) -> bool) -> Result<bool> {
    let _session = MediaSession::open()?;
    let device = Device::first()?;
    match copy_most(film, wish, &device, &mut progress) {
        Ok(Some(is_done)) => Ok(is_done),
        Err(error) if error.code() == ERROR_DISK_FULL.to_hresult() => Err(error),
        Ok(None) | Err(_) => encode(film, wish, &device, &mut progress),
    }
}

fn shape_of(film: &Film, wish: &Wish) -> Result<Shape> {
    let first = film.pieces.first().ok_or_else(Error::empty)?;
    let details = Reader::open(&first.path, None)?.details()?;
    let area = cropped((details.width, details.height), film.crop);
    let (width, height) =
        fit((area.right - area.left) as u32, (area.bottom - area.top) as u32, wish.level);
    Ok(Shape { width, height, rate: wish.rate })
}

fn encode(
    film: &Film,
    wish: &Wish,
    device: &Device,
    progress: &mut dyn FnMut(f32) -> bool,
) -> Result<bool> {
    let shape = shape_of(film, wish)?;
    let painter = Painter::new(device, (shape.width, shape.height), VIDEO)?;
    let writer = open_writer(wish, shape, has_sound(film), device)?;
    let sounds = Sounds::default();
    let mut export = Export { wish, film, device, painter, writer, shape, frames: 0, sounds };
    for index in 0..film.pieces.len() {
        if !export.add(index, progress)? {
            return Ok(false);
        }
    }
    export.writer.finish()?;
    Ok(true)
}

impl Export<'_> {
    fn add(&mut self, index: usize, progress: &mut dyn FnMut(f32) -> bool) -> Result<bool> {
        let film = self.film;
        let piece = &film.pieces[index];
        let (start, total) = (film.start_of(index), film.length().max(1));
        let last = start + film.length_of(piece);
        let end = ticks(film.clock(last));
        let mut frames = Frames::open(piece, self.device)?;
        self.sounds.open(piece)?;
        let rate = self.shape.rate;
        loop {
            let frame = self.frames * u64::from(film.rate) / u64::from(rate);
            if frame >= last {
                break;
            }
            let source = film.source_of(piece, frame.saturating_sub(start));
            let (texture, slice) = frames.at(ticks(piece.middle_of(source)))?;
            let layer = frames.layer(&texture, slice, film.crop, self.shape);
            let sheet = self.empty_frame()?;
            self.painter.paint((&sheet.texture, sheet.slice), &[layer])?;
            self.writer.write_frame(&sheet, self.frames)?;
            self.frames += 1;
            if self.frames.is_multiple_of(u64::from(self.shape.rate) / 2) {
                let time = ticks(clock_of(self.frames, rate));
                self.write_sound(time.min(end))?;
                if is_full(self.wish.path.parent()) {
                    return Err(ERROR_DISK_FULL.into());
                }
                if !progress(frame as f32 / total as f32) {
                    return Ok(false);
                }
            }
        }
        self.write_sound(end)?;
        Ok(true)
    }

    fn write_sound(&mut self, until: i64) -> Result<()> {
        if !self.writer.has_sound() {
            return Ok(());
        }
        match self.sounds.until(until)? {
            Some((place, sound)) => self.writer.write_sound(place, &sound),
            None => Ok(()),
        }
    }

    fn empty_frame(&self) -> Result<Frame> {
        for _ in 0..MOST_WAITS {
            if let Some(frame) = self.writer.empty_frame()? {
                return Ok(frame);
            }
            sleep(WAIT);
        }
        Err(Error::empty())
    }
}

fn has_sound(film: &Film) -> bool {
    film.pieces.iter().flat_map(|piece| &piece.tracks).any(|track| track.volume > 0)
}

fn open_writer(wish: &Wish, shape: Shape, has_sound: bool, device: &Device) -> Result<Writer> {
    let mut problem = MF_E_TOPO_CODEC_NOT_FOUND.into();
    for codec in order_of_choice(wish.codec) {
        let packing = Packing { codec, quality: wish.quality, bits: None, shape, has_sound, is_live: false };
        match Writer::create(&wish.path, &packing, device) {
            Ok(writer) => return Ok(writer),
            Err(error) => problem = error,
        }
    }
    Err(problem)
}
