use crate::Result;
use crate::media::MediaSession;
use crate::clock::SECOND;
use crate::reader::{Details, Picture, Reader, Shot, ticks};
use crate::view::View;
use std::path::Path;
use std::time::Duration;
use windows::core::Error;

const FAR: i64 = 5 * SECOND;
const EXACT_UNTIL: Duration = Duration::from_secs(45);

pub fn details(path: &Path) -> Result<Details> {
    let _session = MediaSession::open()?;
    Reader::open(path, None)?.details()
}

pub fn cover(path: &Path, room: (u32, u32)) -> Result<(Details, Picture)> {
    let _session = MediaSession::open()?;
    let mut view = View::open(path, room)?;
    let shot = view.reader.next_shot()?.ok_or_else(Error::empty)?;
    let picture = view.picture(&shot)?;
    Ok((view.details, picture))
}

pub fn picture_at(path: &Path, time: Duration, room: (u32, u32)) -> Result<Picture> {
    let _session = MediaSession::open()?;
    let mut view = View::open(path, room)?;
    let shot = view.reader.exact_shot(ticks(time))?.ok_or_else(Error::empty)?;
    view.picture(&shot)
}

pub fn pictures(
    path: &Path,
    times: &[Duration],
    room: (u32, u32),
    mut found: impl FnMut(usize, Picture) -> bool,
) -> Result<()> {
    let _session = MediaSession::open()?;
    let mut view = View::open(path, room)?;
    let (mut current, mut next): (Option<Shot>, Option<Shot>) = (None, None);
    for (number, time) in times.iter().map(|time| ticks(*time)).enumerate() {
        if current.as_ref().is_none_or(|shot| time < shot.time || time - shot.time > FAR) {
            (current, next) = (None, view.reader.first_shot_near(time)?);
        }
        while next.as_ref().is_some_and(|shot| current.is_none() || shot.time <= time) {
            current = next.take();
            next = view.reader.next_shot()?;
        }
        if let Some(shot) = &current
            && !found(number, view.picture(shot)?)
        {
            break;
        }
    }
    Ok(())
}

pub fn strip(
    path: &Path,
    count: u32,
    room: (u32, u32),
    mut found: impl FnMut(u32, Picture) -> bool,
) -> Result<()> {
    let _session = MediaSession::open()?;
    let mut view = View::open(path, room)?;
    let is_exact = view.details.length <= EXACT_UNTIL;
    for number in 0..count {
        let time = ticks(view.details.length * (2 * number + 1) / (2 * count.max(1)));
        if !is_exact {
            view.reader.go_to(time)?;
        }
        let shot = if is_exact { view.reader.shot_at(time)? } else { view.reader.next_shot()? };
        let Some(shot) = shot else {
            break;
        };
        if !found(number, view.picture(&shot)?) {
            break;
        }
    }
    Ok(())
}

pub fn shrunk((width, height): (u32, u32), room: (u32, u32)) -> (u32, u32) {
    let across = f64::from(room.0) / f64::from(width.max(1));
    let down = f64::from(room.1) / f64::from(height.max(1));
    let scale = across.min(down).min(1.);
    let even = |side: u32| ((f64::from(side) * scale / 2.).round() as u32 * 2).max(2);
    (even(width), even(height))
}

#[cfg(test)]
mod tests {
    use super::shrunk;

    #[test]
    fn a_picture_keeps_its_form() {
        assert_eq!(shrunk((1920, 1080), (440, 260)), (440, 248));
        assert_eq!(shrunk((720, 1280), (440, 260)), (146, 260));
        assert_eq!(shrunk((320, 180), (440, 260)), (320, 180));
    }
}
