use crate::contents::Item;
use crate::place::{Place, Root};
use std::fs::{Metadata, self};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Condvar, Mutex, PoisonError};
use std::thread;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, SystemTime};
use yncorkit_platform::file::{FoundFile, is_local_file, is_real_folder};

const WORKERS: usize = 4;

#[derive(Default)]
struct Waiting {
    folders: Vec<PathBuf>,
    busy: usize,
}

pub struct Walk<'a> {
    pub place: Place,
    pub min_age: Duration,
    pub min_size: u64,
    pub now: SystemTime,
    pub cancelled: &'a AtomicBool,
}

impl Walk<'_> {
    pub fn find(&self, root: Root) -> Vec<Item> {
        if !fs::symlink_metadata(&root.path).is_ok_and(|details| is_real_folder(&details)) {
            return Vec::new();
        }
        let root = Arc::new(root);
        let waiting = Mutex::new(Waiting { folders: vec![root.path.clone()], busy: 0 });
        let changed = Condvar::new();
        let work = || self.work(&root, &waiting, &changed);
        if !self.place.includes_subfolders() {
            return work();
        }
        thread::scope(|scope| {
            let others: Vec<_> = (1..WORKERS)
                .filter_map(|_| thread::Builder::new().spawn_scoped(scope, work).ok())
                .collect();
            let mut items = work();
            items.extend(others.into_iter().filter_map(|other| other.join().ok()).flatten());
            items
        })
    }

    fn work(&self, root: &Arc<Root>, waiting: &Mutex<Waiting>, changed: &Condvar) -> Vec<Item> {
        let mut items = Vec::new();
        let mut found = Vec::new();
        let mut list = waiting.lock().unwrap_or_else(PoisonError::into_inner);
        loop {
            if let Some(folder) = list.folders.pop() {
                list.busy += 1;
                drop(list);
                self.visit(&folder, root, &mut items, &mut found);
                list = waiting.lock().unwrap_or_else(PoisonError::into_inner);
                list.busy -= 1;
                list.folders.append(&mut found);
                changed.notify_all();
            } else if list.busy == 0 {
                return items;
            } else {
                list = changed.wait(list).unwrap_or_else(PoisonError::into_inner);
            }
        }
    }

    fn visit(
        &self,
        folder: &Path,
        root: &Arc<Root>,
        items: &mut Vec<Item>,
        found: &mut Vec<PathBuf>,
    ) {
        for entry in fs::read_dir(folder).into_iter().flatten().flatten() {
            if self.cancelled.load(Ordering::Relaxed) {
                return;
            }
            let Ok(details) = entry.metadata() else {
                continue;
            };
            if is_real_folder(&details) {
                if self.place.includes_subfolders() {
                    found.push(entry.path());
                }
            } else if self.is_wanted(&details)
                && self.place.accepts(&entry.file_name().to_string_lossy())
                && let Ok(modified) = details.modified()
            {
                items.push(Item {
                    root: root.clone(),
                    file: FoundFile {
                        path: entry.path(),
                        size: details.len(),
                        modified,
                    },
                });
            }
        }
    }

    fn is_wanted(&self, details: &Metadata) -> bool {
        is_local_file(details) && details.len() >= self.min_size && self.is_old(details)
    }

    fn is_old(&self, details: &Metadata) -> bool {
        self.min_age.is_zero()
            || [details.created(), details.modified(), details.accessed()]
                .into_iter()
                .all(|time| {
                    time.is_ok_and(|time| {
                        let age = self.now.duration_since(time).unwrap_or_default();
                        age >= self.min_age
                    })
                })
    }
}
