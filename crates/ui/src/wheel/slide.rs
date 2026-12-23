use crate::style::motion_time;
use gpui::{Pixels, Window, px};
use std::time::{Duration, Instant};

const TOTAL: Duration = Duration::from_millis(500);
const DELAY: f32 = 0.32;

pub struct Slide {
    started_at: Option<Instant>,
    total: f32,
}

impl Slide {
    pub fn new() -> Self {
        Self {
            started_at: None,
            total: motion_time(TOTAL).as_secs_f32(),
        }
    }

    pub fn progress(&mut self, width: f32, window: &Window) -> (f32, f32) {
        if window.viewport_size().width < px(width) {
            return (0., 0.);
        }
        let passed = self.started_at.get_or_insert_with(Instant::now).elapsed().as_secs_f32();
        if passed >= self.total {
            return (1., 1.);
        }
        window.request_animation_frame();
        let part = passed / self.total;
        (ease(part / (1. - DELAY)), ease((part - DELAY) / (1. - DELAY)))
    }
}

pub fn away(width: f32, progress: f32) -> Pixels {
    px(-width * (1. - progress))
}

fn ease(part: f32) -> f32 {
    1. - (1. - part.clamp(0., 1.)).powi(4)
}
