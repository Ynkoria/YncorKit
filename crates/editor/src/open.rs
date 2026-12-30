use crate::{Piece, Track};
use std::path::PathBuf;
use std::sync::Arc;
use yncorkit_video::media::MediaSession;
use yncorkit_video::reader::Reader;
use yncorkit_video::{Details, Frames, Result, SoundKind, frames};

pub fn open(path: PathBuf) -> Result<(Piece, Details)> {
    let _session = MediaSession::open()?;
    let details = Reader::open(&path, None)?.details()?;
    let mut tracks: Vec<_> = SoundKind::found_beside(&path)
        .into_iter()
        .filter(|(_, sound)| Reader::open(sound, None).is_ok_and(|reader| reader.has_sound()))
        .map(|(kind, sound)| Track { kind: Some(kind), path: Arc::new(sound), volume: 100 })
        .collect();
    let path = Arc::new(path);
    if tracks.is_empty() && details.has_sound {
        tracks.push(Track { kind: None, path: path.clone(), volume: 100 });
    }
    let Frames { count, rate } = frames(&path)?;
    Ok((Piece::whole(path, count, rate, tracks), details))
}
