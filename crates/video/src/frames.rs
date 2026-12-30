use crate::Result;
use crate::clock::SECOND;
use crate::media::MediaSession;
use crate::reader::{Reader, ticks};
use std::path::Path;
use std::time::Duration;

const LOOKED_AT: usize = 90;
const TAIL: i64 = 2 * SECOND;
const FASTEST: u32 = 240;
const USUAL: u32 = 30;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Frames {
    pub count: u64,
    pub rate: u32,
}

pub fn clock_of(frame: u64, rate: u32) -> Duration {
    let time = u128::from(frame) * 1_000_000_000 / u128::from(rate.max(1));
    Duration::from_nanos(u64::try_from(time).unwrap_or(u64::MAX))
}

pub fn middle_of(frame: u64, rate: u32) -> Duration {
    clock_of(2 * frame + 1, 2 * rate.max(1))
}

pub fn frame_at(time: Duration, rate: u32) -> u64 {
    (time.as_nanos() * u128::from(rate) / 1_000_000_000) as u64
}

pub fn frames(path: &Path) -> Result<Frames> {
    let _session = MediaSession::open()?;
    let reader = Reader::open(path, None)?;
    reader.keep_packed_video()?;
    let mut times = Vec::new();
    while times.len() < LOOKED_AT
        && let Some(shot) = reader.next_shot()?
    {
        times.push(shot.time);
    }
    let rate = rate_of(&mut times).unwrap_or(USUAL);
    reader.go_to((ticks(reader.length()?) - TAIL).max(0))?;
    let mut last = times.last().copied().unwrap_or(0);
    while let Some(shot) = reader.next_shot()? {
        last = last.max(shot.time);
    }
    Ok(Frames { count: number_of(last, rate) + 1, rate })
}

fn rate_of(times: &mut [i64]) -> Option<u32> {
    times.sort_unstable();
    let gaps = times.windows(2).map(|pair| pair[1] - pair[0]);
    let least = gaps.filter(|gap| *gap > SECOND / i64::from(FASTEST) / 2).min()?;
    Some(((SECOND + least / 2) / least).clamp(1, i64::from(FASTEST)) as u32)
}

fn number_of(time: i64, rate: u32) -> u64 {
    ((time * i64::from(rate) + SECOND / 2) / SECOND).max(0) as u64
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn missing_frames_do_not_change_the_rate() {
        for rate in [30, 60, 120] {
            let mut times: Vec<_> =
                [0, 1, 4, 5, 9].map(|frame| ticks(clock_of(frame, rate))).to_vec();
            assert_eq!(rate_of(&mut times), Some(rate));
            assert_eq!(number_of(times[4], rate), 9);
        }
        assert_eq!(rate_of(&mut [0]), None);
    }

    #[test]
    fn the_middle_belongs_to_its_frame() {
        for frame in [0, 1, 59, 35_999, 863_999] {
            assert_eq!(frame_at(middle_of(frame, 120), 120), frame);
            assert!(middle_of(frame, 120) > clock_of(frame, 120));
        }
    }
}
