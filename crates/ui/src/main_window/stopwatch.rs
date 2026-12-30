use std::time::{Duration, Instant};

const MAX_LAPS: usize = 99;

#[derive(Default)]
pub struct Stopwatch {
    started: Option<Instant>,
    gathered: Duration,
    laps: Vec<Duration>,
}

impl Stopwatch {
    pub fn is_running(&self) -> bool {
        self.started.is_some()
    }

    pub fn total(&self) -> Duration {
        self.gathered + self.started.map_or(Duration::ZERO, |started| started.elapsed())
    }

    pub fn toggle(&mut self) {
        self.gathered = self.total();
        self.started = if self.is_running() { None } else { Some(Instant::now()) };
    }

    pub fn add_lap(&mut self) {
        if self.is_running() && self.laps.len() < MAX_LAPS {
            self.laps.push(self.total());
        }
    }

    pub fn reset(&mut self) {
        *self = Self::default();
    }

    pub fn laps(&self) -> impl DoubleEndedIterator<Item = (usize, Duration, Duration)> {
        self.laps.iter().enumerate().map(|(index, total)| {
            let earlier = index.checked_sub(1).map_or(Duration::ZERO, |earlier| self.laps[earlier]);
            (index + 1, *total - earlier, *total)
        })
    }
}

pub fn written(time: Duration, only_seconds: bool) -> String {
    let seconds = time.as_secs();
    let (hours, minutes, rest) = (seconds / 3600, seconds / 60 % 60, seconds % 60);
    let mut text = format!("{minutes:02}:{rest:02}");
    if hours > 0 {
        text = format!("{hours}:{text}");
    }
    if !only_seconds {
        text += &format!(".{:02}", time.subsec_millis() / 10);
    }
    text
}

#[cfg(test)]
mod tests {
    use super::{Stopwatch, written};
    use std::time::Duration;

    #[test]
    fn times_are_written_in_full() {
        let time = Duration::from_millis(3_725_430);
        assert_eq!(written(time, false), "1:02:05.43");
        assert_eq!(written(time, true), "1:02:05");
        assert_eq!(written(Duration::ZERO, false), "00:00.00");
    }

    #[test]
    fn laps_show_their_own_length() {
        let second = Duration::from_secs(1);
        let watch = Stopwatch { laps: vec![second, second * 3], ..Stopwatch::default() };
        let laps: Vec<_> = watch.laps().collect();
        assert_eq!(laps, [(1, second, second), (2, second * 2, second * 3)]);
    }

    #[test]
    fn a_paused_watch_stands_still() {
        let mut watch = Stopwatch::default();
        watch.add_lap();
        watch.toggle();
        watch.toggle();
        let total = watch.total();
        assert!(!watch.is_running() && watch.total() == total && watch.laps().count() == 0);
    }
}
