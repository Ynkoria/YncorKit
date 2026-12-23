use crate::finding::{Finding, Status};
use yncorkit_platform::Result;
use yncorkit_platform::printing::stuck_jobs;

pub fn check() -> Result<Vec<Finding>> {
    let count = stuck_jobs()?;
    if count == 0 {
        return Ok(Vec::new());
    }
    let mut finding = Finding::current("print_queue_stuck", Status::Fixable, 3);
    finding.count = count;
    Ok(vec![finding])
}
