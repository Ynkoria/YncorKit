use super::parts::{Parts, number_of};
use super::voice::Sounds;
use super::{Wish, encode, has_sound, shape_of};
use crate::{Film, Piece};
use std::path::Path;
use windows::Win32::Foundation::ERROR_DISK_FULL;
use windows::core::Error;
use yncorkit_video::joiner::{Joiner, time_of};
use yncorkit_video::reader::{Reader, ticks};
use yncorkit_video::room::is_full;
use yncorkit_video::{Codec, Result, order_of_choice};
use yncorkit_video::device::Device;

const LEAST_SECONDS: u64 = 5;
const TRIAL_SECONDS: u64 = 2;
const MOST_LARGER: u64 = 115;

struct Quick<'a> {
    film: &'a Film,
    wish: &'a Wish,
    device: &'a Device,
    parts: Parts,
    joiner: Joiner,
    sounds: Sounds,
    codec: Codec,
    done: u64,
}

struct Stretch<'a> {
    path: &'a Path,
    start: u64,
    end: u64,
}

pub fn copy_most(
    film: &Film,
    wish: &Wish,
    device: &Device,
    progress: &mut dyn FnMut(f32) -> bool,
) -> Result<Option<bool>> {
    let keys = film.pieces.iter().map(|piece| first_key(film, wish, piece));
    let keys = keys.collect::<Result<Vec<_>>>()?;
    let copies = || film.pieces.iter().zip(&keys).filter_map(|(piece, key)| Some((piece, (*key)?)));
    let copied: u64 = copies().map(|(piece, key)| piece.end - key).sum();
    let Some((first, _)) = copies().next().filter(|_| copied >= LEAST_SECONDS * u64::from(film.rate))
    else {
        return Ok(None);
    };
    let mut parts = Parts::beside(&wish.path);
    let mut tried = Vec::new();
    for (piece, key) in copies() {
        if !tried.contains(&&piece.path) {
            if !is_alike(film, wish, piece, key, &mut parts, device)? {
                return Ok(None);
            }
            tried.push(&piece.path);
        }
    }
    let like = Reader::open_packed(&first.path)?;
    let codec = like.details()?.codec.ok_or_else(Error::empty)?;
    let joiner = Joiner::create(&wish.path, &like, has_sound(film).then_some(wish.quality))?;
    let sounds = Sounds::default();
    let mut quick = Quick { film, wish, device, parts, joiner, sounds, codec, done: 0 };
    for (index, key) in keys.into_iter().enumerate() {
        if !quick.add(index, key, progress)? {
            return Ok(Some(false));
        }
    }
    quick.joiner.finish()?;
    Ok(Some(true))
}

impl Quick<'_> {
    fn add(
        &mut self,
        index: usize,
        key: Option<u64>,
        progress: &mut dyn FnMut(f32) -> bool,
    ) -> Result<bool> {
        let piece = &self.film.pieces[index];
        self.sounds.open(piece)?;
        let head = Piece { end: key.unwrap_or(piece.end), ..piece.clone() };
        if head.start < head.end && !self.add_new(&head, progress)? {
            return Ok(false);
        }
        let Some(start) = key else {
            return Ok(true);
        };
        self.append(&Stretch { path: &piece.path, start, end: piece.end }, progress)
    }

    fn add_new(&mut self, piece: &Piece, progress: &mut dyn FnMut(f32) -> bool) -> Result<bool> {
        let film = alone(self.film, piece);
        let path = self.parts.next();
        let (done, count) = (self.done as f32, film.length());
        let total = self.film.length().max(1) as f32;
        let wish = Wish { path: path.clone(), ..self.wish.clone() };
        let mut passed = |part: f32| progress((done + part * count as f32) / total);
        if !encode(&film, &wish, self.device, &mut passed)? {
            return Ok(false);
        }
        self.append(&Stretch { path: &path, start: 0, end: count }, &mut |_| progress((done + count as f32) / total))
    }

    fn append(
        &mut self,
        stretch: &Stretch,
        progress: &mut dyn FnMut(f32) -> bool,
    ) -> Result<bool> {
        let (rate, total) = (self.film.rate, self.film.length().max(1));
        let reader = packed_from(stretch.path, stretch.start, rate)?;
        let mut last = None;
        while let Some(shot) = reader.next_shot()? {
            let number = number_of(shot.time, rate);
            if number < stretch.start {
                continue;
            }
            if number >= stretch.end {
                break;
            }
            let is_right = if last.is_none() {
                number == stretch.start && shot.is_key(self.codec)?
            } else {
                last < Some(number)
            };
            if !is_right {
                return Err(Error::empty());
            }
            last = Some(number);
            shot.leave_out_false_key(self.codec)?;
            let place = self.done + number - stretch.start;
            self.joiner.write_packed(&shot, time_of(place, rate) - shot.time)?;
            if place.is_multiple_of(u64::from(rate) / 2) {
                self.write_sound(place)?;
                if is_full(self.wish.path.parent()) {
                    return Err(ERROR_DISK_FULL.into());
                }
                if !progress(place as f32 / total as f32) {
                    return Ok(false);
                }
            }
        }
        last.ok_or_else(Error::empty)?;
        self.done += stretch.end - stretch.start;
        self.write_sound(self.done)?;
        Ok(true)
    }

    fn write_sound(&mut self, frame: u64) -> Result<()> {
        if !has_sound(self.film) {
            return Ok(());
        }
        match self.sounds.until(ticks(self.film.clock(frame)))? {
            Some((place, sound)) => self.joiner.write_sound(place, &sound),
            None => Ok(()),
        }
    }
}

fn first_key(film: &Film, wish: &Wish, piece: &Piece) -> Result<Option<u64>> {
    let is_same = film.crop.is_none()
        && piece.speed == 100
        && piece.rate == film.rate
        && wish.rate == film.rate;
    if !is_same {
        return Ok(None);
    }
    let details = Reader::open_packed(&piece.path)?.details()?;
    let shape = shape_of(film, wish)?;
    let is_fitting = (details.width, details.height) == (shape.width, shape.height);
    let wanted = order_of_choice(wish.codec).first().copied();
    let Some(codec) = details.codec.filter(|codec| is_fitting && Some(*codec) == wanted) else {
        return Ok(None);
    };
    let reader = packed_from(&piece.path, piece.start, piece.rate)?;
    while let Some(shot) = reader.next_shot()? {
        let number = number_of(shot.time, piece.rate);
        if number >= piece.end {
            break;
        }
        if number >= piece.start && shot.is_key(codec)? {
            return Ok(Some(number));
        }
    }
    Ok(None)
}

fn is_alike(
    film: &Film,
    wish: &Wish,
    piece: &Piece,
    key: u64,
    parts: &mut Parts,
    device: &Device,
) -> Result<bool> {
    let end = piece.end.min(key + TRIAL_SECONDS * u64::from(piece.rate));
    let trial = Piece { start: key, end, tracks: Vec::new(), ..piece.clone() };
    let wish = Wish { path: parts.next(), ..wish.clone() };
    encode(&alone(film, &trial), &wish, device, &mut |_| true)?;
    let old = weigh(&Stretch { path: &piece.path, start: key, end }, piece.rate)?;
    let new = weigh(&Stretch { path: &wish.path, start: 0, end: end - key }, piece.rate)?;
    let is_same = old.0 == new.0 && old.1 == new.1 && !old.1.is_empty();
    Ok(is_same && old.2 * 100 <= new.2 * MOST_LARGER)
}

fn weigh(stretch: &Stretch, rate: u32) -> Result<(Codec, Vec<Vec<u8>>, u64)> {
    let codec = Reader::open_packed(stretch.path)?.details()?.codec.ok_or_else(Error::empty)?;
    let reader = packed_from(stretch.path, stretch.start, rate)?;
    let (mut heads, mut size) = (Vec::new(), 0);
    while let Some(shot) = reader.next_shot()? {
        let number = number_of(shot.time, rate);
        if number >= stretch.end {
            break;
        }
        if number >= stretch.start {
            if size == 0 {
                heads = shot.heads(codec)?;
            }
            size += shot.size()?;
        }
    }
    Ok((codec, heads, size))
}

fn packed_from(path: &Path, frame: u64, rate: u32) -> Result<Reader> {
    let reader = Reader::open_packed(path)?;
    reader.keep_packed_video()?;
    if frame > 0 {
        reader.go_to(time_of(frame, rate))?;
    }
    Ok(reader)
}

fn alone(film: &Film, piece: &Piece) -> Film {
    let piece = Piece { tracks: Vec::new(), ..piece.clone() };
    Film { pieces: vec![piece], ..film.clone() }
}
