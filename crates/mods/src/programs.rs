use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use yncorkit_platform::folders;

const MAX_DEPTH: usize = 4;

pub fn start_menu() -> Vec<String> {
    found().into_values().map(|path| name_of(&path)).collect()
}

pub fn program_file(name: &str) -> Option<PathBuf> {
    found().remove(&name.to_lowercase())
}

fn found() -> BTreeMap<String, PathBuf> {
    let mut found = BTreeMap::new();
    for folder in folders::start_menu() {
        search(&folder, 0, &mut found);
    }
    found
}

fn name_of(path: &Path) -> String {
    path.file_stem().unwrap_or_default().to_string_lossy().into_owned()
}

fn search(folder: &Path, depth: usize, found: &mut BTreeMap<String, PathBuf>) {
    let entries = fs::read_dir(folder).into_iter().flatten().flatten();
    let paths: Vec<PathBuf> = entries.map(|entry| entry.path()).collect();
    for path in paths {
        if path.is_dir() {
            if depth < MAX_DEPTH {
                search(&path, depth + 1, found);
            }
        } else if path.extension().is_some_and(|kind| kind.eq_ignore_ascii_case("lnk")) {
            found.insert(name_of(&path).to_lowercase(), path);
        }
    }
}
