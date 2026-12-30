use std::fs::remove_file;
use std::path::{Path, PathBuf};
use std::thread::sleep;
use std::time::Duration;
use yncorkit_video::clock::SECOND;

const ATTEMPTS: u32 = 20;
const PAUSE: Duration = Duration::from_millis(25);

pub struct Parts {
    beside: PathBuf,
    made: Vec<PathBuf>,
}

impl Parts {
    pub fn beside(path: &Path) -> Self {
        Self { beside: path.to_owned(), made: Vec::new() }
    }

    pub fn next(&mut self) -> PathBuf {
        let path = self.beside.with_extension(format!("part{}", self.made.len()));
        self.made.push(path.clone());
        path
    }
}

impl Drop for Parts {
    fn drop(&mut self) {
        for path in &self.made {
            let is_kept = |_: &u32| remove_file(path).is_err() && path.exists();
            (0..ATTEMPTS).take_while(is_kept).for_each(|_| sleep(PAUSE));
        }
    }
}

pub fn number_of(time: i64, rate: u32) -> u64 {
    ((time.max(0) * i64::from(rate) + SECOND / 2) / SECOND) as u64
}

#[cfg(test)]
mod tests {
    use super::*;
    use yncorkit_video::joiner::time_of;

    #[test]
    fn every_time_leads_back_to_its_frame() {
        for rate in [30, 60, 120] {
            assert!((0..5000).all(|frame| number_of(time_of(frame, rate), rate) == frame));
        }
    }
}
