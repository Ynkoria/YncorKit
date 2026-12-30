use crate::Measurement;

const GIGABYTE: u64 = 1024 * 1024 * 1024;
const MANY_DAYS: u64 = 7;
const MANY_APPS: usize = 10;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Topic {
    Processor,
    Memory,
    DiskBusy,
    DiskSpace,
    DiskType,
    Power,
    Uptime,
    Startup,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum State {
    Fine,
    Attention,
    Slow,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Value {
    Percent(usize),
    Size(u64),
    Days(u64),
    Count(usize),
    Nothing,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Check {
    pub topic: Topic,
    pub state: State,
    pub value: Value,
}

impl Topic {
    pub const ALL: [Self; 8] = [
        Self::Processor,
        Self::Memory,
        Self::DiskBusy,
        Self::DiskSpace,
        Self::DiskType,
        Self::Power,
        Self::Uptime,
        Self::Startup,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Self::Processor => "processor",
            Self::Memory => "memory",
            Self::DiskBusy => "disk_busy",
            Self::DiskSpace => "disk_space",
            Self::DiskType => "disk_type",
            Self::Power => "power",
            Self::Uptime => "uptime",
            Self::Startup => "startup",
        }
    }

    pub fn can_be_slow(self) -> bool {
        matches!(self, Self::Processor | Self::Memory | Self::DiskBusy | Self::DiskSpace)
    }

    fn check(self, measured: &Measurement) -> Option<Check> {
        let attention = |found| if found { State::Attention } else { State::Fine };
        let percent = |part: f32| (part * 100.).round() as usize;
        let (state, value) = match self {
            Self::Processor => {
                let used = percent(measured.processor?);
                (level(used, 60, 85), Value::Percent(used))
            }
            Self::Memory => {
                let used = percent(measured.memory?);
                (level(used, 80, 90), Value::Percent(used))
            }
            Self::DiskBusy => {
                let used = percent(measured.disk_busy?);
                (level(used, 60, 90), Value::Percent(used))
            }
            Self::DiskSpace => {
                let free = measured.disk_free?;
                let state = if free < 5 * GIGABYTE {
                    State::Slow
                } else {
                    attention(free < 20 * GIGABYTE)
                };
                (state, Value::Size(free))
            }
            Self::DiskType => (attention(measured.spinning_disk?), Value::Nothing),
            Self::Power => (attention(measured.saves_power?), Value::Nothing),
            Self::Uptime => {
                let days = measured.running_for.as_secs() / (24 * 60 * 60);
                (attention(days >= MANY_DAYS), Value::Days(days))
            }
            Self::Startup => {
                let count = measured.startup_apps;
                let many = count >= MANY_APPS || measured.heavy_startup;
                (attention(many), Value::Count(count))
            }
        };
        Some(Check { topic: self, state, value })
    }
}

fn level(used: usize, attention: usize, slow: usize) -> State {
    if used >= slow {
        State::Slow
    } else if used >= attention {
        State::Attention
    } else {
        State::Fine
    }
}

impl Measurement {
    pub fn checks(&self) -> Vec<Check> {
        let mut checks: Vec<_> = Topic::ALL.iter().filter_map(|topic| topic.check(self)).collect();
        checks.sort_by_key(|check| std::cmp::Reverse(check.state));
        checks
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;

    fn state(measured: &Measurement, topic: Topic) -> Option<State> {
        measured.checks().iter().find(|check| check.topic == topic).map(|check| check.state)
    }

    #[test]
    fn a_calm_computer_has_nothing_to_report() {
        let calm = Measurement {
            processor: Some(0.1),
            memory: Some(0.5),
            disk_busy: Some(0.02),
            disk_free: Some(200 * GIGABYTE),
            spinning_disk: Some(false),
            saves_power: Some(false),
            running_for: Duration::from_secs(3600),
            ..Measurement::default()
        };
        assert_eq!(calm.checks().len(), Topic::ALL.len());
        assert!(calm.checks().iter().all(|check| check.state == State::Fine));
    }

    #[test]
    fn the_worst_comes_first_and_unknown_values_are_left_out() {
        let busy = Measurement {
            processor: Some(0.7),
            memory: Some(0.95),
            disk_free: Some(3 * GIGABYTE),
            spinning_disk: Some(true),
            running_for: Duration::from_secs(9 * 24 * 60 * 60),
            startup_apps: 12,
            ..Measurement::default()
        };
        let topics: Vec<_> = busy.checks().iter().map(|check| (check.topic, check.state)).collect();
        assert_eq!(topics[0], (Topic::Memory, State::Slow));
        assert_eq!(topics[1], (Topic::DiskSpace, State::Slow));
        assert_eq!(state(&busy, Topic::Processor), Some(State::Attention));
        assert_eq!(state(&busy, Topic::DiskType), Some(State::Attention));
        assert_eq!(state(&busy, Topic::Uptime), Some(State::Attention));
        assert_eq!(state(&busy, Topic::Startup), Some(State::Attention));
        assert_eq!(state(&busy, Topic::DiskBusy), None);
        assert_eq!(state(&busy, Topic::Power), None);
    }

    #[test]
    fn only_some_topics_can_be_slow() {
        let worst = Measurement {
            processor: Some(1.),
            memory: Some(1.),
            disk_busy: Some(1.),
            disk_free: Some(0),
            spinning_disk: Some(true),
            saves_power: Some(true),
            running_for: Duration::from_secs(u64::from(u32::MAX)),
            startup_apps: 99,
            heavy_startup: true,
            ..Measurement::default()
        };
        for check in worst.checks() {
            assert_eq!(check.state == State::Slow, check.topic.can_be_slow(), "{check:?}");
        }
    }
}
