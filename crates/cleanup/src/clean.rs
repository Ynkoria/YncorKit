use crate::contents::Item;
use std::collections::{BTreeSet, HashMap};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use yncorkit_platform::file::{Skipped, self};
use yncorkit_platform::recycle_bin::{BinSize, Sent, self};

#[derive(Clone, Debug)]
pub enum Choice {
    Delete(Vec<Item>),
    Recycle(Vec<Item>),
    EmptyBin(BinSize),
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Amount {
    pub files: usize,
    pub bytes: u64,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Report {
    pub deleted: Amount,
    pub recycled: Amount,
    pub in_use: usize,
    pub no_room_in_bin: usize,
    pub left: usize,
    pub stopped: bool,
}

#[derive(Debug, Default)]
pub struct Progress {
    pub done: AtomicUsize,
    pub cancelled: AtomicBool,
}

impl Amount {
    pub fn add(&mut self, files: usize, bytes: u64) {
        self.files += files;
        self.bytes += bytes;
    }
}

impl Choice {
    fn order(&self) -> u8 {
        match self {
            Self::EmptyBin(_) => 0,
            Self::Delete(_) => 1,
            Self::Recycle(_) => 2,
        }
    }
}

impl Report {
    fn skip(&mut self, reason: Skipped, count: usize) {
        match reason {
            Skipped::InUse => self.in_use += count,
            Skipped::NoRoomInBin => self.no_room_in_bin += count,
            Skipped::Changed | Skipped::Denied => self.left += count,
            Skipped::Missing => {}
        }
    }
}

pub fn clean(mut choices: Vec<Choice>, progress: &Progress) -> Report {
    let mut report = Report::default();
    choices.sort_by_key(Choice::order);
    for choice in choices {
        match choice {
            Choice::EmptyBin(expected) => empty_bin(expected, progress, &mut report),
            Choice::Delete(items) => {
                let folders = remove(&items, progress, &mut report, false);
                remove_empty_folders(folders);
            }
            Choice::Recycle(items) => {
                remove(&items, progress, &mut report, true);
            }
        }
    }
    report.stopped = progress.cancelled.load(Ordering::Relaxed);
    report
}

fn empty_bin(expected: BinSize, progress: &Progress, report: &mut Report) {
    if progress.cancelled.load(Ordering::Relaxed) {
        return;
    }
    let unchanged = recycle_bin::size(None).is_ok_and(|size| size == expected);
    if unchanged && recycle_bin::empty().is_ok() {
        report.deleted.add(expected.items, expected.bytes);
    } else {
        report.skip(Skipped::Changed, expected.items);
    }
    progress.done.fetch_add(expected.items, Ordering::Relaxed);
}

fn remove(
    items: &[Item],
    progress: &Progress,
    report: &mut Report,
    to_bin: bool,
) -> BTreeSet<(PathBuf, PathBuf)> {
    let mut folders = BTreeSet::new();
    let mut locks = HashMap::new();
    for item in items {
        if progress.cancelled.load(Ordering::Relaxed) {
            break;
        }
        let root = &item.root;
        let locked = root.lock.as_ref().is_some_and(|lock| {
            *locks.entry(lock).or_insert_with(|| file::is_locked(lock))
        });
        let result = if locked {
            Err(Skipped::InUse)
        } else if to_bin {
            recycle_bin::send(&item.file, &root.path)
        } else {
            file::delete(&item.file, &root.path).map(|()| Sent::Deleted)
        };
        match result {
            Ok(Sent::ToBin) => report.recycled.add(1, item.file.size),
            Ok(Sent::Deleted) => {
                report.deleted.add(1, item.file.size);
                if let Some(folder) = item.file.path.parent() {
                    folders.insert((folder.to_owned(), root.path.clone()));
                }
            }
            Err(reason) => report.skip(reason, 1),
        }
        progress.done.fetch_add(1, Ordering::Relaxed);
    }
    folders
}

fn remove_empty_folders(folders: BTreeSet<(PathBuf, PathBuf)>) {
    for (folder, root) in folders.into_iter().rev() {
        let mut current: &Path = &folder;
        while current != root && fs::remove_dir(current).is_ok() {
            let Some(parent) = current.parent() else {
                break;
            };
            current = parent;
        }
    }
}

#[cfg(test)]
mod tests;
