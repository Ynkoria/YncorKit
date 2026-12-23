mod condition;
mod matching;
mod query;
#[cfg(test)]
mod tests;

use crate::finding::Finding;
use crate::period::Period;
use std::time::SystemTime;
use yncorkit_platform::{Result, events};

pub fn scan(channel: &'static str, period: Period) -> Result<Vec<Finding>> {
    let mut records = events::read(channel, &query::build(channel, period))?;
    let now = SystemTime::now();
    records.retain(|record| matching::is_in_range(channel, record, period, now));
    Ok(matching::findings(
        channel,
        &records,
        condition::status,
    ))
}
