use crate::files::names_in;
use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;
use yncorkit_platform::file::is_locked;
use yncorkit_platform::folder_watch::FolderWatch;

const CHECK: Duration = Duration::from_secs(1);
const CALM: Duration = Duration::from_secs(2);

#[derive(Clone, Default)]
pub struct Placed(Arc<Mutex<HashSet<PathBuf>>>);

impl Placed {
    pub fn add(&self, file: &Path) {
        if let Ok(mut placed) = self.0.lock() {
            placed.insert(file.to_owned());
        }
    }

    fn forget_folder(&self, folder: &Path) {
        if let Ok(mut placed) = self.0.lock() {
            placed.retain(|file| file.parent() != Some(folder));
        }
    }

    fn take(&self, file: &Path) -> bool {
        self.0.lock().is_ok_and(|mut placed| placed.remove(file))
    }
}

pub fn watch(
    folder: &Path,
    placed: &Placed,
    may_continue: impl Fn() -> bool,
    arrived: impl Fn(Vec<PathBuf>),
) {
    let Ok(watch) = FolderWatch::start(folder) else {
        return;
    };
    placed.forget_folder(folder);
    let mut known: HashSet<String> = names_in(folder).into_iter().map(|(name, _)| name).collect();
    let mut is_waiting = false;
    while may_continue() {
        if !watch.wait(CHECK) && !is_waiting {
            continue;
        }
        thread::sleep(CALM);
        let names = names_in(folder);
        let present: HashSet<_> = names.iter().map(|(name, _)| name.clone()).collect();
        known.retain(|name| present.contains(name));
        let mut files = Vec::new();
        is_waiting = false;
        for (name, is_ready) in names {
            if !is_ready || known.contains(&name) {
                continue;
            }
            let path = folder.join(&name);
            if is_locked(&path) {
                is_waiting = true;
                continue;
            }
            known.insert(name);
            if !placed.take(&path) {
                files.push(path);
            }
        }
        if !files.is_empty() && may_continue() {
            arrived(files);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::sync::mpsc;
    use std::fs;

    #[test]
    fn only_new_files_that_no_mod_placed_arrive() {
        let folder = std::env::temp_dir().join(format!("yncorkit-watch-{}", std::process::id()));
        assert!(fs::create_dir_all(&folder).is_ok());
        assert!(fs::write(folder.join("old.txt"), "").is_ok());
        let (placed, running) = (Placed::default(), Arc::new(AtomicBool::new(true)));
        let (sender, receiver) = mpsc::channel();
        let watcher = {
            let (folder, placed, running) = (folder.clone(), placed.clone(), running.clone());
            thread::spawn(move || {
                watch(&folder, &placed, || running.load(Ordering::Relaxed), |files| {
                    let _ = sender.send(files);
                });
            })
        };
        thread::sleep(Duration::from_millis(500));
        placed.add(&folder.join("placed.txt"));
        for name in ["placed.txt", "new.txt", "half.crdownload"] {
            assert!(fs::write(folder.join(name), "").is_ok());
        }
        let found = receiver.recv_timeout(Duration::from_secs(8));
        assert_eq!(found, Ok(vec![folder.join("new.txt")]));
        running.store(false, Ordering::Relaxed);
        assert!(watcher.join().is_ok());
        let _ = fs::remove_dir_all(&folder);
    }
}
