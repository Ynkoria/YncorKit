// Modified by YNCOR for YncorKit.
pub use std::time::{Instant, SystemTime};

pub trait Clock {
    fn utc_now(&self) -> SystemTime;
    fn now(&self) -> Instant;
}

