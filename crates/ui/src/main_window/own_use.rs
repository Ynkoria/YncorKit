use crate::wheel::main_is_seen;
use gpui::*;
use std::collections::VecDeque;
use std::thread::available_parallelism;
use std::time::{Duration, Instant};
use super::{MainWindow, Page};
use yncorkit_platform::process::{OwnUse, own_use};

const PACE: Duration = Duration::from_secs(1);
const LATE: Duration = Duration::from_secs(4);
pub const SECONDS: usize = 60;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Moment {
    pub memory: u64,
    pub processor: f32,
}

#[derive(Default)]
pub struct Monitor {
    pub moments: VecDeque<Moment>,
    pub now: Option<OwnUse>,
    earlier: Option<(Instant, Duration)>,
    _watching: Option<Task<()>>,
}

impl Monitor {
    fn add(&mut self, at: Instant, found: OwnUse, cores: u32) {
        let earlier = self.earlier.replace((at, found.processor));
        self.now = Some(found);
        let Some((before, used)) = earlier else {
            return;
        };
        let passed = at.duration_since(before);
        if passed > LATE {
            self.moments.clear();
            return;
        }
        let available = passed.as_secs_f32() * cores as f32;
        if available > 0. {
            let used = found.processor.saturating_sub(used).as_secs_f32();
            self.moments.push_back(Moment {
                memory: found.memory,
                processor: (used / available).min(1.),
            });
        }
        while self.moments.len() > SECONDS {
            self.moments.pop_front();
        }
    }

    fn rest(&mut self) {
        self.moments.clear();
        self.earlier = None;
    }

    pub fn most(&self) -> Option<Moment> {
        self.moments.iter().copied().reduce(|most, moment| Moment {
            memory: most.memory.max(moment.memory),
            processor: most.processor.max(moment.processor),
        })
    }

    pub fn usual_processor(&self) -> Option<f32> {
        let sum: f32 = self.moments.iter().map(|moment| moment.processor).sum();
        (!self.moments.is_empty()).then(|| sum / self.moments.len() as f32)
    }
}

impl MainWindow {
    pub fn update_monitor(&mut self, cx: &mut Context<Self>) {
        let is_wanted = match self.page {
            Page::Settings => true,
            Page::Developer => self.developer.shows_use,
            _ => false,
        };
        if !is_wanted {
            self.monitor = Monitor::default();
        } else if self.monitor._watching.is_none() {
            self.monitor._watching = Some(watch(cx));
        }
    }

    pub fn show_own_use(&mut self, is_shown: bool, cx: &mut Context<Self>) {
        self.developer.shows_use = is_shown;
        self.update_monitor(cx);
        cx.notify();
    }

    pub fn heavy_work(&self) -> Option<&'static str> {
        let is_exporting = self.editor.as_ref().is_some_and(|editor| editor.export.is_some());
        if self.filming.is_active() {
            Some("recording")
        } else if is_exporting {
            Some("exporting")
        } else {
            self.replay.is_running().then_some("replaying")
        }
    }
}

fn watch(cx: &mut Context<MainWindow>) -> Task<()> {
    cx.spawn(async move |this, cx| {
        let cores = available_parallelism().map_or(1, |cores| cores.get() as u32);
        loop {
            let is_seen = cx.update(|cx| main_is_seen(cx));
            let found = if is_seen { cx.background_spawn(async { own_use() }).await } else { None };
            let updated = this.update(cx, |this, cx| {
                if !is_seen {
                    this.monitor.rest();
                } else if let Some(found) = found {
                    this.monitor.add(Instant::now(), found, cores);
                    cx.notify();
                }
            });
            if updated.is_err() {
                return;
            }
            cx.background_executor().timer(PACE).await;
        }
    })
}

#[cfg(test)]
mod tests {
    use super::{Duration, Instant, Monitor, OwnUse, SECONDS};

    fn found(memory: u64, millis: u64) -> OwnUse {
        OwnUse { memory, processor: Duration::from_millis(millis), ..OwnUse::default() }
    }

    #[test]
    fn processor_use_is_a_share_of_every_core() {
        let (mut monitor, start) = (Monitor::default(), Instant::now());
        monitor.add(start, found(10, 500), 4);
        assert!(monitor.moments.is_empty());
        monitor.add(start + Duration::from_secs(1), found(30, 900), 4);
        monitor.add(start + Duration::from_secs(2), found(20, 900), 4);
        let most = monitor.most();
        assert!(most.is_some_and(|most| most.memory == 30 && (most.processor - 0.1).abs() < 0.001));
        assert!(monitor.usual_processor().is_some_and(|usual| (usual - 0.05).abs() < 0.001));
    }

    #[test]
    fn old_moments_are_dropped_and_a_pause_starts_again() {
        let (mut monitor, start) = (Monitor::default(), Instant::now());
        for second in 0..100 {
            monitor.add(start + Duration::from_secs(second), found(1, second), 1);
        }
        assert_eq!(monitor.moments.len(), SECONDS);
        monitor.add(start + Duration::from_secs(200), found(1, 200), 1);
        assert!(monitor.moments.is_empty());
    }
}
