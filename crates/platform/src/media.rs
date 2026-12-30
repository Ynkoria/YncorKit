use crate::Result;
use crate::com::ComSession;
use crate::time::from_filetime;
use windows::Media::Control::{
    GlobalSystemMediaTransportControlsSession as Session,
    GlobalSystemMediaTransportControlsSessionManager as Manager,
    GlobalSystemMediaTransportControlsSessionPlaybackStatus as Status,
};
use std::time::{Duration, SystemTime};
use windows::Storage::Streams::{Buffer, DataReader, InputStreamOptions};
use windows::Win32::System::Com::COINIT_MULTITHREADED;

const LARGEST_PICTURE: u32 = 4 * 1024 * 1024;

#[derive(Clone, Debug, PartialEq)]
pub struct Player {
    pub id: String,
    pub title: String,
    pub artist: String,
    pub is_playing: bool,
    pub can_toggle: bool,
    pub can_next: bool,
    pub can_previous: bool,
    pub position: Duration,
    pub length: Duration,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Press {
    Toggle,
    Next,
    Previous,
}

pub fn read_players() -> Result<Vec<Player>> {
    let _com = ComSession::open(COINIT_MULTITHREADED);
    Ok(sessions()?.iter().filter_map(|session| read(session).ok()).collect())
}

pub fn press(id: &str, press: Press) -> Result<bool> {
    let _com = ComSession::open(COINIT_MULTITHREADED);
    for session in sessions()? {
        if session.SourceAppUserModelId()?.to_string_lossy() == id {
            return match press {
                Press::Toggle => session.TryTogglePlayPauseAsync()?,
                Press::Next => session.TrySkipNextAsync()?,
                Press::Previous => session.TrySkipPreviousAsync()?,
            }
            .join();
        }
    }
    Ok(false)
}

fn sessions() -> Result<Vec<Session>> {
    let sessions = Manager::RequestAsync()?.join()?.GetSessions()?;
    Ok(sessions.into_iter().collect())
}

fn read(session: &Session) -> Result<Player> {
    let playback = session.GetPlaybackInfo()?;
    let controls = playback.Controls()?;
    let details = session.TryGetMediaPropertiesAsync()?.join()?;
    let is_playing = playback.PlaybackStatus()? == Status::Playing;
    let (position, length) = times(session, is_playing).unwrap_or_default();
    Ok(Player {
        id: session.SourceAppUserModelId()?.to_string_lossy(),
        title: details.Title()?.to_string_lossy(),
        artist: details.Artist()?.to_string_lossy(),
        is_playing,
        can_toggle: controls.IsPlayPauseToggleEnabled()?,
        can_next: controls.IsNextEnabled()?,
        can_previous: controls.IsPreviousEnabled()?,
        position,
        length,
    })
}

fn times(session: &Session, is_playing: bool) -> Result<(Duration, Duration)> {
    let times = session.GetTimelineProperties()?;
    let span = |ticks: i64| Duration::from_nanos(u64::try_from(ticks).unwrap_or(0).saturating_mul(100));
    let start = times.StartTime()?.Duration;
    let length = span(times.EndTime()?.Duration - start);
    let told = span(times.Position()?.Duration - start);
    let updated = from_filetime(u64::try_from(times.LastUpdatedTime()?.UniversalTime).unwrap_or(0));
    let passed = SystemTime::now().duration_since(updated).unwrap_or_default();
    let position = if is_playing { told.saturating_add(passed) } else { told };
    Ok((position.min(length), length))
}

pub fn picture(id: &str) -> Result<Vec<u8>> {
    let _com = ComSession::open(COINIT_MULTITHREADED);
    for session in sessions()? {
        if session.SourceAppUserModelId()?.to_string_lossy() != id {
            continue;
        }
        let details = session.TryGetMediaPropertiesAsync()?.join()?;
        let stream = details.Thumbnail()?.OpenReadAsync()?.join()?;
        let size = stream.Size()?.min(u64::from(LARGEST_PICTURE)) as u32;
        let buffer = Buffer::Create(size)?;
        let read = stream.ReadAsync(&buffer, size, InputStreamOptions::None)?.join()?;
        let mut bytes = vec![0; read.Length()? as usize];
        DataReader::FromBuffer(&read)?.ReadBytes(&mut bytes)?;
        return Ok(bytes);
    }
    Ok(Vec::new())
}
