use crate::contents::Item;
use crate::place::{Place, Root};
use std::fs::{Metadata, self};
use std::path::Path;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, SystemTime};
use yncorkit_platform::file::{FoundFile, is_local_file, is_real_folder};

pub struct Walk<'a> {
    pub place: Place,
    pub min_age: Duration,
    pub min_size: u64,
    pub now: SystemTime,
    pub cancelled: &'a AtomicBool,
}

impl Walk<'_> {
    pub fn find(&self, root: Root) -> Vec<Item> {
        let mut items = Vec::new();
        if fs::symlink_metadata(&root.path).is_ok_and(|details| is_real_folder(&details)) {
            let root = Arc::new(root);
            self.visit(&root.path, &root, &mut items);
        }
        items
    }

    fn visit(&self, folder: &Path, root: &Arc<Root>, items: &mut Vec<Item>) {
        for entry in fs::read_dir(folder).into_iter().flatten().flatten() {
            if self.cancelled.load(Ordering::Relaxed) {
                return;
            }
            let Ok(details) = entry.metadata() else {
                continue;
            };
            if is_real_folder(&details) {
                if self.place.includes_subfolders() {
                    self.visit(&entry.path(), root, items);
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
