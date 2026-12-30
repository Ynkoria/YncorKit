use crate::taskbar::settings::{BarStyle, Part};
use std::time::{Duration, Instant};
use yncorkit_platform::bar::{WindowsLook, is_quiet, windows_look};
use yncorkit_platform::load::{Battery, ProcessorTimes, battery, memory, saves_power};
use yncorkit_platform::network::{Adapter, AdapterKind, Traffic};
use yncorkit_platform::sound::{Level, Source, read_levels};
use yncorkit_platform::time::{LocalTime, now};

const FAST: Duration = Duration::from_secs(1);
const SLOW: Duration = Duration::from_secs(4);
const QUIET_LOOK: Duration = Duration::from_secs(5);

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Facts {
    pub time: Option<LocalTime>,
    pub down: Option<u64>,
    pub up: Option<u64>,
    pub processor: Option<u32>,
    pub memory: Option<u32>,
    pub battery: Option<(u8, bool)>,
    pub volume: Option<(u32, bool)>,
    pub saves_power: bool,
    pub adapter: Option<AdapterKind>,
    pub is_quiet: bool,
    pub windows: WindowsLook,
}

#[derive(Default)]
pub struct Reader {
    processor: Option<ProcessorTimes>,
    traffic: Option<(Adapter, Traffic, Instant)>,
    quiet: Option<(bool, Instant)>,
}

pub fn pause(style: &BarStyle) -> Duration {
    let live = [Part::Network, Part::Processor, Part::Memory, Part::Volume, Part::Quick];
    let is_live = live.iter().any(|part| style.parts.has(*part));
    if is_live || style.parts.seconds { FAST } else { SLOW }
}

impl Reader {
    pub fn read(&mut self, style: &BarStyle) -> Facts {
        let has = |part| style.parts.has(part);
        let mut time = now();
        if !style.parts.seconds {
            time.second = 0;
        }
        let mut facts = Facts { time: Some(time), windows: windows_look(), ..Facts::default() };
        if has(Part::Network) {
            (facts.down, facts.up) = self.speed().unzip();
        }
        if has(Part::Quick) {
            facts.adapter = Adapter::active().ok().map(|adapter| adapter.kind);
        }
        if has(Part::Notices) {
            facts.is_quiet = self.is_quiet();
        }
        if has(Part::Processor) {
            let new = ProcessorTimes::read().ok();
            let used = new.zip(self.processor).and_then(|(new, old)| new.use_since(old));
            facts.processor = used.map(|used| (used * 100.).round() as u32);
            self.processor = new;
        }
        if has(Part::Memory) {
            let used = memory().ok().filter(|memory| memory.total > 0);
            facts.memory = used.map(|memory| (memory.used * 100 / memory.total) as u32);
        }
        let battery = battery();
        let is_plugged = battery.is_none_or(|Battery { plugged_in, .. }| plugged_in);
        facts.battery = battery.map(|battery| (battery.percent, battery.plugged_in));
        facts.saves_power = !is_plugged || saves_power() == Some(true);
        if has(Part::Volume) || has(Part::Quick) {
            let level = read_levels().ok().and_then(|levels| {
                levels.into_iter().find(|(source, _)| *source == Source::Output)
            });
            facts.volume = level.map(|(_, Level { volume, muted })| (volume, muted));
        }
        facts
    }

    fn is_quiet(&mut self) -> bool {
        match self.quiet {
            Some((known, time)) if time.elapsed() < QUIET_LOOK => known,
            _ => self.quiet.insert((is_quiet(), Instant::now())).0,
        }
    }

    fn speed(&mut self) -> Option<(u64, u64)> {
        let adapter = Adapter::active().ok()?;
        let traffic = adapter.traffic().ok()?;
        let new = (adapter, traffic, Instant::now());
        let (old_adapter, old, time) = self.traffic.replace(new)?;
        if !old_adapter.is_same(&new.0) {
            return None;
        }
        let passed = new.2.duration_since(time).as_secs_f64().max(0.1);
        let speed = |new: u64, old: u64| (new.saturating_sub(old) as f64 / passed) as u64;
        Some((speed(traffic.received, old.received), speed(traffic.sent, old.sent)))
    }
}
