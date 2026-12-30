mod devices;
mod disk;
mod network;
mod printing;
mod security;
mod services;
mod version;

use crate::event;
use crate::finding::Finding;
use crate::period::Period;
pub use yncorkit_platform::Error;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Check {
    SystemRecords,
    ApplicationRecords,
    PrintRecords,
    ComponentRecords,
    SharedFolderRecords,
    Services,
    PrintQueue,
    Network,
    Disk,
    Devices,
    Security,
    Version,
}

pub const ALL_CHECKS: [Check; 12] = [
    Check::Disk,
    Check::Devices,
    Check::Security,
    Check::Version,
    Check::Services,
    Check::PrintQueue,
    Check::PrintRecords,
    Check::ComponentRecords,
    Check::SharedFolderRecords,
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
            Self::ComponentRecords => "component_records",
            Self::SharedFolderRecords => "shared_folder_records",
            Self::Services => "services",
            Self::PrintQueue => "printing",
            Self::Network => "network",
            Self::Disk => "disk",
            Self::Devices => "devices",
            Self::Security => "security",
            Self::Version => "windows_version",
        }
    }

    pub fn run(self, period: Period) -> Result<Vec<Finding>, Error> {
        match self {
            Self::SystemRecords => event::scan("System", period),
            Self::ApplicationRecords => event::scan("Application", period),
            Self::PrintRecords => event::scan("Microsoft-Windows-PrintService/Admin", period),
            Self::ComponentRecords => event::scan_components(period),
            Self::SharedFolderRecords => event::scan_shared_folders(period),
            Self::Services => Ok(services::check()),
            Self::PrintQueue => printing::check(),
            Self::Network => network::check(),
            Self::Disk => disk::check(),
            Self::Devices => Ok(devices::check()),
            Self::Security => security::check(),
            Self::Version => Ok(version::check()),
        }
    }
}
