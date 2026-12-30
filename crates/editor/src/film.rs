use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;
use yncorkit_video::{SoundKind, clock_of, middle_of};

pub const SPEEDS: [u32; 7] = [25, 50, 75, 100, 150, 200, 400];

const NORMAL: u32 = 100;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Crop {
    pub left: f32,
    pub top: f32,
    pub right: f32,
    pub bottom: f32,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Track {
    pub kind: Option<SoundKind>,
    pub path: Arc<PathBuf>,
    pub volume: u32,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Piece {
    pub path: Arc<PathBuf>,
    pub start: u64,
    pub end: u64,
    pub count: u64,
    pub rate: u32,
    pub speed: u32,
    pub tracks: Vec<Track>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Film {
    pub pieces: Vec<Piece>,
    pub crop: Option<Crop>,
    pub rate: u32,
}

impl Piece {
    pub fn whole(path: Arc<PathBuf>, count: u64, rate: u32, tracks: Vec<Track>) -> Self {
        Self { path, start: 0, end: count, count, rate: rate.max(1), speed: NORMAL, tracks }
    }

    pub fn volume(&self, kind: Option<SoundKind>) -> u32 {
        self.tracks.iter().find(|track| track.kind == kind).map_or(0, |track| track.volume)
    }

    pub fn pace(&self) -> f64 {
        f64::from(self.speed.max(1)) / f64::from(NORMAL)
    }

    pub fn starts_at(&self) -> Duration {
        clock_of(self.start, self.rate)
    }

    pub fn ends_at(&self) -> Duration {
        clock_of(self.end, self.rate)
    }

    pub fn middle_of(&self, frame: u64) -> Duration {
        middle_of(frame, self.rate)
    }

    pub fn goes_on_in(&self, next: &Self) -> bool {
        self.end == next.start && Self { start: self.start, end: self.end, ..next.clone() } == *self
    }

    fn per_film_frame(&self, rate: u32) -> (u64, u64) {
        let taken = u64::from(self.rate) * u64::from(self.speed.max(1));
        (taken, u64::from(rate.max(1)) * u64::from(NORMAL))
    }
}

impl Film {
    pub fn of(piece: Piece) -> Self {
        Self { rate: piece.rate, pieces: vec![piece], crop: None }
    }

    pub fn clock(&self, frame: u64) -> Duration {
        clock_of(frame, self.rate)
    }

    pub fn length_of(&self, piece: &Piece) -> u64 {
        let (taken, shown) = piece.per_film_frame(self.rate);
        (((piece.end - piece.start) * shown + taken / 2) / taken).max(1)
    }

    pub fn length(&self) -> u64 {
        self.pieces.iter().map(|piece| self.length_of(piece)).sum()
    }

    pub fn last(&self) -> u64 {
        self.length().saturating_sub(1)
    }

    pub fn start_of(&self, index: usize) -> u64 {
        self.pieces.iter().take(index).map(|piece| self.length_of(piece)).sum()
    }

    pub fn source_of(&self, piece: &Piece, passed: u64) -> u64 {
        let (taken, shown) = piece.per_film_frame(self.rate);
        (piece.start + passed * taken / shown).min(piece.end.saturating_sub(1))
    }

    pub fn find(&self, frame: u64) -> Option<(usize, u64)> {
        let mut start = 0;
        for (index, piece) in self.pieces.iter().enumerate() {
            let length = self.length_of(piece);
            if frame < start + length {
                return Some((index, self.source_of(piece, frame - start)));
            }
            start += length;
        }
        self.pieces.last().map(|piece| (self.pieces.len() - 1, piece.end.saturating_sub(1)))
    }

    pub fn frame_of(&self, index: usize, source: u64) -> u64 {
        let passed = self.pieces.get(index).map_or(0, |piece| {
            let (taken, shown) = piece.per_film_frame(self.rate);
            let source = source.clamp(piece.start, piece.end) - piece.start;
            (source * shown).div_ceil(taken).min(self.length_of(piece) - 1)
        });
        self.start_of(index) + passed
    }

    pub fn edge_at(&self, index: usize, frame: u64) -> u64 {
        let Some(piece) = self.pieces.get(index) else {
            return 0;
        };
        let (taken, shown) = piece.per_film_frame(self.rate);
        let start = self.start_of(index);
        let moved = (start.abs_diff(frame) * taken + shown / 2) / shown;
        if frame < start {
            piece.start.saturating_sub(moved)
        } else {
            (piece.start + moved).min(piece.count)
        }
    }

    pub fn split(&mut self, frame: u64) -> bool {
        let Some((index, place)) = self.find(frame).filter(|_| frame < self.length()) else {
            return false;
        };
        let piece = &mut self.pieces[index];
        if place <= piece.start {
            return false;
        }
        let second = Piece { start: place, ..piece.clone() };
        piece.end = place;
        self.pieces.insert(index + 1, second);
        true
    }

    pub fn start_here(&mut self, frame: u64) -> bool {
        self.find(frame).is_some_and(|(index, place)| self.stretch(index, false, place))
    }

    pub fn end_here(&mut self, frame: u64) -> bool {
        self.find(frame).is_some_and(|(index, place)| self.stretch(index, true, place + 1))
    }

    pub fn stretch(&mut self, index: usize, is_end: bool, place: u64) -> bool {
        let Some(piece) = self.pieces.get_mut(index) else {
            return false;
        };
        let place = if is_end {
            place.min(piece.count).max(piece.start + 1)
        } else {
            place.min(piece.end.saturating_sub(1))
        };
        let side = if is_end { &mut piece.end } else { &mut piece.start };
        std::mem::replace(side, place) != place
    }

    pub fn join(&mut self, piece: Piece) {
        self.rate = self.rate.max(piece.rate);
        self.pieces.push(piece);
    }

    pub fn kinds(&self) -> Vec<Option<SoundKind>> {
        let mut kinds = Vec::new();
        for track in self.pieces.iter().flat_map(|piece| &piece.tracks) {
            if !kinds.contains(&track.kind) {
                kinds.push(track.kind);
            }
        }
        kinds
    }

    pub fn is_muted(&self, kind: Option<SoundKind>) -> bool {
        self.pieces.iter().all(|piece| piece.volume(kind) == 0)
    }

    pub fn mute(&mut self, kind: Option<SoundKind>, is_muted: bool) {
        let tracks = self.pieces.iter_mut().flat_map(|piece| &mut piece.tracks);
        for track in tracks.filter(|track| track.kind == kind) {
            track.volume = if is_muted { 0 } else { 100 };
        }
    }

    pub fn remove(&mut self, index: usize) -> bool {
        let can_remove = self.pieces.len() > 1 && index < self.pieces.len();
        if can_remove {
            self.pieces.remove(index);
        }
        can_remove
    }

    pub fn shift(&mut self, index: usize, is_later: bool) -> Option<usize> {
        let target = if is_later { index + 1 } else { index.checked_sub(1)? };
        if index.max(target) >= self.pieces.len() {
            return None;
        }
        self.pieces.swap(index, target);
        Some(target)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn piece(count: u64, rate: u32) -> Piece {
        Piece::whole(Arc::new("a.mp4".into()), count, rate, Vec::new())
    }

    fn film() -> Film {
        Film::of(piece(600, 60))
    }

    #[test]
    fn cutting_out_one_frame_joins_the_rest() {
        let mut film = film();
        assert!(film.split(240) && film.split(241));
        assert_eq!(film.length_of(&film.pieces[1]), 1);
        assert!(film.remove(1));
        assert_eq!(film.length(), 599);
        assert_eq!((film.find(239), film.find(240)), (Some((0, 239)), Some((1, 241))));
        assert_eq!(film.start_of(1), 240);
    }

    #[test]
    fn every_frame_is_found_again() {
        let mut film = film();
        film.split(77);
        film.split(300);
        for frame in 0..film.length() {
            let (index, source) = film.find(frame).unwrap_or_default();
            assert_eq!((source, film.frame_of(index, source)), (frame, frame));
        }
    }

    #[test]
    fn speed_changes_the_length() {
        let mut film = film();
        film.pieces[0].speed = 200;
        assert_eq!((film.length(), film.find(120)), (300, Some((0, 240))));
        assert!(film.start_here(60));
        assert_eq!(film.pieces[0].start, 120);
        film.pieces[0].speed = 75;
        assert_eq!(film.length(), 640);
    }

    #[test]
    fn a_faster_recording_keeps_all_its_frames() {
        let mut film = Film::of(piece(30, 30));
        film.join(piece(120, 120));
        assert_eq!((film.rate, film.length(), film.start_of(1)), (120, 240, 120));
        assert_eq!((film.find(7), film.find(121)), (Some((0, 1)), Some((1, 1))));
    }

    #[test]
    fn a_shortened_piece_can_grow_again() {
        let mut film = film();
        assert!(film.stretch(0, false, 180) && film.stretch(0, true, 420));
        assert_eq!((film.length(), film.edge_at(0, 10)), (240, 190));
        film.split(100);
        assert_eq!(film.edge_at(1, 90), 270);
        assert!(film.stretch(1, true, 9000) && film.stretch(1, true, 0));
        assert_eq!(film.length(), 101);
    }

    #[test]
    fn the_shown_frame_stays_in_the_piece() {
        let mut film = film();
        assert!(film.end_here(99) && film.start_here(50));
        assert_eq!((film.pieces[0].start, film.pieces[0].end, film.length()), (50, 100, 50));
        assert!(!film.end_here(49));
    }

    #[test]
    fn only_an_untouched_cut_goes_on() {
        let mut film = film();
        film.split(100);
        assert!(film.pieces[0].goes_on_in(&film.pieces[1]));
        film.pieces[1].speed = 200;
        assert!(!film.pieces[0].goes_on_in(&film.pieces[1]));
    }

    #[test]
    fn a_muted_sound_is_silent_everywhere() {
        let mut film = film();
        let kind = Some(SoundKind::Microphone);
        let path = film.pieces[0].path.clone();
        film.pieces[0].tracks.push(Track { kind, path, volume: 60 });
        assert!(film.split(300));
        film.mute(kind, true);
        assert!(film.is_muted(kind) && film.kinds() == [kind]);
        film.mute(kind, false);
        assert_eq!(film.pieces[1].volume(kind), 100);
    }

    #[test]
    fn impossible_changes_are_refused() {
        let mut film = film();
        assert!(!film.split(0) && !film.split(600));
        assert!(!film.remove(0) && !film.start_here(0) && !film.end_here(599));
        assert_eq!((film.shift(0, true), film.shift(0, false)), (None, None));
    }
}
