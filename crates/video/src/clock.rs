use windows::Win32::System::Performance::{QueryPerformanceCounter, QueryPerformanceFrequency};

pub const SECOND: i64 = 10_000_000;

pub fn now() -> i64 {
    let (mut count, mut pace) = (0, 0);
    unsafe {
        let _ = QueryPerformanceCounter(&mut count);
        let _ = QueryPerformanceFrequency(&mut pace);
    }
    (i128::from(count) * i128::from(SECOND) / i128::from(pace.max(1))) as i64
}

pub struct Clock {
    start: i64,
    paused_at: Option<i64>,
    paused: i64,
}

impl Clock {
    pub fn start(now: i64) -> Self {
        Self { start: now, paused_at: None, paused: 0 }
    }

    pub fn place(&self, time: i64) -> i64 {
        time.min(self.paused_at.unwrap_or(i64::MAX)) - self.start - self.paused
    }

    pub fn is_paused(&self) -> bool {
        self.paused_at.is_some()
    }

    pub fn pause(&mut self, now: i64) {
        self.paused_at.get_or_insert(now);
    }

    pub fn resume(&mut self, now: i64) {
        if let Some(start) = self.paused_at.take() {
            self.paused += now - start;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_break_does_not_count() {
        let mut clock = Clock::start(100);
        assert_eq!(clock.place(150), 50);
        clock.pause(200);
        assert_eq!(clock.place(900), 100);
        clock.resume(1000);
        assert_eq!(clock.place(1010), 110);
    }
}
