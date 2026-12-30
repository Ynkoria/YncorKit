mod proxy;
mod service;
mod store;
#[cfg(test)]
mod tests;

pub use yncorkit_platform::folders::app_data;
pub use yncorkit_platform::safe_file;

pub use service::Services;
use service::CAN_START_SERVICES;
use std::io;
use yncorkit_platform::network::Connectivity;
use yncorkit_platform::{network, printing, shell};
use yncorkit_risk::{Operation, Step, Undo};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Action {
    DnsCache,
    Proxy,
    Explorer,
    Display,
    StoreCache,
    StoreDownloads,
    NameLookup,
    PrintQueue,
    StartServices(Services),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Outcome {
    Done,
    NothingToDo,
    NotInstalled,
    NotSolved,
    Declined,
}

pub const ALL_ACTIONS: [Action; 6] = [
    Action::DnsCache,
    Action::Proxy,
    Action::StoreDownloads,
    Action::StoreCache,
    Action::Explorer,
    Action::Display,
];

pub const ALL_REPAIRS: [Action; 5] = [
    Action::NameLookup,
    Action::PrintQueue,
    Action::StartServices(Services::Printing),
    Action::StartServices(Services::Network),
    Action::StartServices(Services::Updates),
];

impl Action {
    pub fn repair_of(problem: &str) -> Option<Self> {
        match problem {
            "name_lookup_failed" => Some(Self::NameLookup),
            "print_queue_stuck" => Some(Self::PrintQueue),
            _ if !CAN_START_SERVICES => None,
            _ => {
                let services = Services::ALL.into_iter();
                let mut services = services.filter(|services| services.action_name() == problem);
                services.next().map(Self::StartServices)
            }
        }
    }

    pub fn is_available(self) -> bool {
        self != Self::Proxy || cfg!(not(feature = "store"))
    }

    pub fn is_repair(self) -> bool {
        ALL_REPAIRS.contains(&self)
    }

    pub fn name(self) -> &'static str {
        match self {
            Self::DnsCache => "dns_cache",
            Self::Proxy => "proxy",
            Self::Explorer => "explorer",
            Self::Display => "display",
            Self::StoreCache => "store_cache",
            Self::StoreDownloads => "store_downloads",
            Self::NameLookup => "name_lookup",
            Self::PrintQueue => "print_queue",
            Self::StartServices(services) => services.action_name(),
        }
    }

    pub fn run(self) -> io::Result<Outcome> {
        if !self.is_available() {
            return Ok(Outcome::NothingToDo);
        }
        match self {
            Self::DnsCache => {
                network::clear_name_cache()?;
                Ok(Outcome::Done)
            }
            Self::Proxy => proxy::turn_off(),
            Self::Explorer => finished(shell::restart_explorer()?),
            Self::Display => {
                shell::refresh_display()?;
                Ok(Outcome::Done)
            }
            Self::StoreCache => store::reset_cache(),
            Self::StoreDownloads => store::open_downloads(),
            Self::NameLookup => {
                network::clear_name_cache()?;
                Ok(solved(network::connectivity()? == Connectivity::Online))
            }
            Self::PrintQueue => match printing::cancel_stuck_jobs()? {
                0 => Ok(Outcome::NothingToDo),
                _ => Ok(solved(printing::stuck_jobs()? == 0)),
            },
            Self::StartServices(services) => services.start(),
        }
    }

    pub fn step(self) -> Step {
        match self {
            Self::DnsCache | Self::NameLookup => Step::new(Operation::RefreshRecord),
            Self::StoreDownloads => Step::new(Operation::Read),
            Self::StoreCache => Step::new(Operation::DeleteFile),
            Self::Explorer | Self::Display => Step::new(Operation::Interrupt),
            Self::StartServices(_) => Step {
                administrator: true,
                ..Step::new(Operation::StartService)
            },
            Self::Proxy => Step {
                undo: Undo::Possible,
                ..Step::new(Operation::ChangeSetting)
            },
            Self::PrintQueue => Step {
                undo: Undo::Impossible,
                redoable: true,
                ..Step::new(Operation::RemoveJob)
            },
        }
    }

    pub fn needs_approval(self) -> bool {
        !matches!(self, Self::DnsCache | Self::StoreDownloads)
    }

    pub fn can_undo(self) -> bool {
        self == Self::Proxy && self.is_available() && proxy::has_backup()
    }

    pub fn undo(self) -> io::Result<Outcome> {
        match self {
            Self::Proxy => proxy::restore(),
            _ => Ok(Outcome::NothingToDo),
        }
    }
}

fn solved(is_solved: bool) -> Outcome {
    if is_solved { Outcome::Done } else { Outcome::NotSolved }
}

fn finished(success: bool) -> io::Result<Outcome> {
    if success {
        Ok(Outcome::Done)
    } else {
        Err(io::ErrorKind::TimedOut.into())
    }
}
