mod condition;
mod matching;
mod query;
mod resolved;
#[cfg(test)]
mod tests;

use crate::finding::Finding;
use crate::period::Period;
use crate::{database, rule};
use std::cmp::Reverse;
use std::collections::BTreeSet;
use std::time::SystemTime;
use yncorkit_platform::{Result, events};

pub const MAIN_CHANNELS: [&str; 3] = ["System", "Application", "Microsoft-Windows-PrintService/Admin"];
const SHARED_FOLDER_CHANNELS: [&str; 2] = ["Microsoft-Windows-SmbClient/Security", "Microsoft-Windows-SmbClient/Audit"];

pub fn scan(channel: &'static str, period: Period) -> Result<Vec<Finding>> {
    read(channel, period, query::build(channel, period))
}

pub fn scan_components(period: Period) -> Result<Vec<Finding>> {
    let channels: BTreeSet<_> = rule::all().map(|rule| rule.channel).collect();
    let is_component = |channel: &&str| !MAIN_CHANNELS.contains(channel) && !SHARED_FOLDER_CHANNELS.contains(channel);
    let mut findings = Vec::new();
    for channel in channels.into_iter().filter(is_component) {
        if events::exists(channel).unwrap_or(false) {
            findings.extend(read_known(channel, period)?);
        }
    }
    Ok(findings)
}

pub fn scan_shared_folders(period: Period) -> Result<Vec<Finding>> {
    let mut findings = Vec::new();
    for channel in SHARED_FOLDER_CHANNELS {
        if events::exists(channel)? {
            findings.extend(read_known(channel, period)?);
        }
    }
    Ok(findings)
}

fn read_known(channel: &'static str, period: Period) -> Result<Vec<Finding>> {
    let mut findings = read(channel, period, query::known(channel, period))?;
    findings.retain(|finding| finding.name != matching::UNRECOGNIZED);
    Ok(findings)
}

fn read(channel: &'static str, period: Period, queries: Vec<String>) -> Result<Vec<Finding>> {
    if !database::is_ready() {
        return Err(events::unreadable());
    }
    let mut records = Vec::new();
    for query in queries {
        records.extend(events::read(channel, &query)?);
    }
    records.sort_by_key(|record| Reverse(record.record_id));
    records.dedup_by_key(|record| record.record_id);
    let now = SystemTime::now();
    records.retain(|record| matching::is_in_range(channel, record, period, now));
    Ok(matching::findings(channel, &records, condition::status))
}
