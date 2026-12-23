use crate::finding::{Finding, Status};
use yncorkit_platform::Result;
use yncorkit_platform::network::{Connectivity, connectivity};

pub fn check() -> Result<Vec<Finding>> {
    Ok(match connectivity()? {
        Connectivity::Online => Vec::new(),
        Connectivity::Offline => vec![Finding::current("offline", Status::Manual, 3)],
        Connectivity::NameLookupFailed => vec![Finding::current("name_lookup_failed", Status::Fixable, 2)],
    })
}
