pub mod backup;
mod crash;
pub mod guard;
mod part;
mod paused;
mod report;

pub use crash::Crash;
pub use part::{is_suspect, part_of};
pub use paused::{Paused, Risky};
pub use report::{PAGE as REPORT_PAGE, report};

use std::sync::atomic::{AtomicBool, Ordering};

static IS_ASKED: AtomicBool = AtomicBool::new(false);

pub fn ask_for_safe_mode() {
    IS_ASKED.store(true, Ordering::Release);
}

pub fn is_safe_mode_asked() -> bool {
    IS_ASKED.swap(false, Ordering::AcqRel)
}
