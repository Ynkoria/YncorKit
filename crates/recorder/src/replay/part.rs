use std::fs;
use std::path::PathBuf;
use std::sync::OnceLock;
use std::thread::sleep;
use std::time::{Duration, Instant};
use windows::Win32::Foundation::ERROR_TIMEOUT;
use yncorkit_video::Result;

const PATIENCE: Duration = Duration::from_secs(15);
const PAUSE: Duration = Duration::from_millis(20);

pub struct Part {
    pub path: PathBuf,
    pub first: u64,
    pub closed: OnceLock<Result<()>>,
}

impl Part {
    pub fn new(path: PathBuf, first: u64) -> Self {
        Self { path, first, closed: OnceLock::new() }
    }

    pub fn wait(&self) -> Result<()> {
        let start = Instant::now();
        while start.elapsed() < PATIENCE {
            if let Some(closed) = self.closed.get() {
                return closed.clone();
            }
            sleep(PAUSE);
        }
        Err(ERROR_TIMEOUT.into())
    }
}

impl Drop for Part {
    fn drop(&mut self) {
        let _ = fs::remove_file(&self.path);
    }
}

pub fn needed<T>(parts: &[T], first_of: impl Fn(&T) -> u64, start: u64) -> usize {
    parts.iter().rposition(|part| first_of(part) <= start).unwrap_or(0)
}

#[cfg(test)]
mod tests {
    use super::needed;

    #[test]
    fn only_parts_before_the_start_are_left_out() {
        let parts = [0, 600, 1200, 1800];
        let count = |start| needed(&parts, |first| *first, start);
        assert_eq!([0, 599, 600, 1300, 9000].map(count), [0, 0, 1, 2, 3]);
        assert_eq!(needed(&[] as &[u64], |first| *first, 5), 0);
    }
}
