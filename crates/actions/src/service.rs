use crate::Outcome;
use std::io;
use std::thread;
use std::time::{Duration, Instant};
use yncorkit_platform::{service, shell};

pub const CAN_START_SERVICES: bool = cfg!(not(feature = "store"));
const PROMPT_LIMIT: Duration = Duration::from_secs(90);
const START_LIMIT: Duration = Duration::from_secs(15);

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Services {
    Printing,
    Network,
    Updates,
}

impl Services {
    pub const ALL: [Self; 3] = [Self::Printing, Self::Network, Self::Updates];

    pub fn action_name(self) -> &'static str {
        match self {
            Self::Printing => "print_service",
            Self::Network => "network_service",
            Self::Updates => "update_service",
        }
    }

    pub fn names(self) -> &'static [&'static str] {
        match self {
            Self::Printing => &["Spooler"],
            Self::Network => &["Dhcp", "Dnscache", "NlaSvc", "netprofm"],
            Self::Updates => &["wuauserv", "BITS", "UsoSvc", "CryptSvc"],
        }
    }

    pub fn start(self) -> io::Result<Outcome> {
        if !CAN_START_SERVICES {
            return Ok(Outcome::NothingToDo);
        }
        let stopped = self.stopped();
        if stopped.is_empty() {
            return Ok(Outcome::NothingToDo);
        }
        for name in stopped {
            if !shell::start_service(name, PROMPT_LIMIT)? {
                return Ok(Outcome::Declined);
            }
        }
        let start = Instant::now();
        while !self.stopped().is_empty() {
            if start.elapsed() > START_LIMIT {
                return Ok(Outcome::NotSolved);
            }
            thread::sleep(Duration::from_millis(250));
        }
        Ok(Outcome::Done)
    }

    fn stopped(self) -> Vec<&'static str> {
        let can_start = |name: &&str| service::status(name).is_ok_and(|status| status.can_start());
        self.names().iter().copied().filter(can_start).collect()
    }
}
