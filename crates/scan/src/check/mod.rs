mod disk;
mod network;
mod printing;
mod services;

use crate::event;
use crate::finding::Finding;
use crate::period::Period;
pub use yncorkit_platform::Error;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Check {
    SystemRecords,
    ApplicationRecords,
    PrintRecords,
    Services,
    PrintQueue,
    Network,
    Disk,
}

pub const ALL_CHECKS: [Check; 7] = [
    Check::Disk,
    Check::Services,
    Check::PrintQueue,
    Check::PrintRecords,
    Check::ApplicationRecords,
    Check::SystemRecords,
    Check::Network,
];

impl Check {
    pub fn name(self) -> &'static str {
        match self {
            Self::SystemRecords => "system_records",
            Self::ApplicationRecords => "application_records",
            Self::PrintRecords => "print_records",
            Self::Services => "services",
            Self::PrintQueue => "printing",
            Self::Network => "network",
            Self::Disk => "disk",
        }
    }

    pub fn run(self, period: Period) -> Result<Vec<Finding>, Error> {
        match self {
            Self::SystemRecords => event::scan("System", period),
            Self::ApplicationRecords => event::scan("Application", period),
            Self::PrintRecords => event::scan("Microsoft-Windows-PrintService/Admin", period),
            Self::Services => Ok(services::check()),
            Self::PrintQueue => printing::check(),
            Self::Network => network::check(),
            Self::Disk => disk::check(),
        }
    }
}
