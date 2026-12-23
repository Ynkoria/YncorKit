use crate::place::Root;
use std::fs;
use std::path::{Path, PathBuf};
use yncorkit_platform::{file, folders};

const CHROMIUM: [&str; 6] = [
    "Google/Chrome/User Data",
    "Microsoft/Edge/User Data",
    "BraveSoftware/Brave-Browser/User Data",
    "Vivaldi/User Data",
    "Chromium/User Data",
    "Opera Software/Opera Stable",
];
const CHROMIUM_CACHES: [&str; 3] = ["Cache", "Code Cache", "GPUCache"];
const OPERA: &str = "Opera Software/Opera Stable";
const FIREFOX: &str = "Mozilla/Firefox/Profiles";
const COOKIES: [&str; 5] = [
    "Cookies",
    "Cookies-journal",
    "cookies.sqlite",
    "cookies.sqlite-wal",
    "cookies.sqlite-shm",
];

pub fn is_cookie_file(name: &str) -> bool {
    COOKIES.contains(&name)
}

pub fn cache_roots() -> Vec<Root> {
    let (Ok(local), Ok(roaming)) = (folders::local(), folders::roaming()) else {
        return Vec::new();
    };
    let mut roots = Vec::new();
    for browser in CHROMIUM {
        let data = local.join(browser);
        let lock = if browser == OPERA { roaming.join(OPERA) } else { data.clone() };
        let lock = lock.join("lockfile");
        for profile in subfolders(&data).into_iter().chain([data]) {
            roots.extend(CHROMIUM_CACHES.map(|name| Root {
                path: profile.join(name),
                lock: Some(lock.clone()),
            }));
        }
    }
    roots.extend(subfolders(&local.join(FIREFOX)).into_iter().map(|profile| Root {
        lock: profile
            .file_name()
            .map(|name| roaming.join(FIREFOX).join(name).join("parent.lock")),
        path: profile.join("cache2"),
    }));
    existing(roots)
}

pub fn cookie_roots() -> Vec<Root> {
    let (Ok(local), Ok(roaming)) = (folders::local(), folders::roaming()) else {
        return Vec::new();
    };
    let chromium = CHROMIUM.map(|browser| {
        if browser == OPERA { roaming.join(browser) } else { local.join(browser) }
    });
    let mut roots = Vec::new();
    for data in chromium {
        let lock = data.join("lockfile");
        for profile in subfolders(&data).into_iter().chain([data]) {
            roots.push(Root {
                path: profile.join("Network"),
                lock: Some(lock.clone()),
            });
        }
    }
    roots.extend(subfolders(&roaming.join(FIREFOX)).into_iter().map(|profile| Root {
        lock: Some(profile.join("parent.lock")),
        path: profile,
    }));
    existing(roots)
}

fn existing(mut roots: Vec<Root>) -> Vec<Root> {
    roots.retain(|root| is_real_folder(&root.path));
    roots
}

fn subfolders(folder: &Path) -> Vec<PathBuf> {
    if !is_real_folder(folder) {
        return Vec::new();
    }
    let entries = fs::read_dir(folder).into_iter().flatten().flatten();
    entries
        .map(|entry| entry.path())
        .filter(|path| is_real_folder(path))
        .collect()
}

fn is_real_folder(path: &Path) -> bool {
    fs::symlink_metadata(path).is_ok_and(|details| file::is_real_folder(&details))
}
