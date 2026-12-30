use crate::settings::{self, Settings};
use std::path::{Path, PathBuf};
use std::sync::{Mutex, PoisonError};
use std::time::{Duration, SystemTime, UNIX_EPOCH};
use std::{fs, io};
use yncorkit_actions::{app_data, safe_file};
use yncorkit_platform::journal;

const FOLDER: &str = "backups";
const VERSION_NAME: &str = "version";
const MOST: usize = 6;
pub const STEADY_AFTER: Duration = Duration::from_secs(3 * 60);

static TURN: Mutex<()> = Mutex::new(());

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Steady,
    Version,
    Risk,
    Return,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Backup {
    at: u64,
    pub kind: Kind,
    path: PathBuf,
}

impl Kind {
    const ALL: [Self; 4] = [Self::Steady, Self::Version, Self::Risk, Self::Return];

    pub fn name(self) -> &'static str {
        match self {
            Self::Steady => "steady",
            Self::Version => "version",
            Self::Risk => "risk",
            Self::Return => "return",
        }
    }
}

impl Backup {
    pub fn time(&self) -> SystemTime {
        UNIX_EPOCH + Duration::from_secs(self.at)
    }

    pub fn settings(&self) -> Option<Settings> {
        settings::whole(&fs::read_to_string(&self.path).ok()?)
    }
}

pub fn all() -> Vec<Backup> {
    folder().map(|folder| all_in(&folder)).unwrap_or_default()
}

pub fn steady() -> Option<Backup> {
    all().into_iter().find(|backup| backup.kind == Kind::Steady && backup.settings().is_some())
}

pub fn keep(kind: Kind, content: &str) {
    let kept = folder().ok_or_else(|| io::Error::other("no folder"));
    let now = SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_secs();
    if let Err(error) = kept.and_then(|folder| keep_in(&folder, kind, content, now)) {
        journal::note(format_args!("Could not back up the settings: {error}"));
    }
}

pub fn keep_for_new_version() {
    let Some(folder) = folder() else {
        return;
    };
    let (path, version) = (folder.join(VERSION_NAME), env!("CARGO_PKG_VERSION"));
    if fs::read_to_string(&path).is_ok_and(|known| known == version) {
        return;
    }
    if let Some(content) = settings::content() {
        keep(Kind::Version, &content);
    }
    let _ = safe_file::write(&path, version);
}

pub fn put_back(backup: &Backup) -> bool {
    let Some(content) = backup.settings().and_then(|settings| settings.written()) else {
        return false;
    };
    if let Some(used) = settings::content() {
        keep(Kind::Return, &used);
    }
    settings::write(&content).is_ok()
}

fn folder() -> Option<PathBuf> {
    Some(app_data().ok()?.join(FOLDER))
}

fn all_in(folder: &Path) -> Vec<Backup> {
    let files = fs::read_dir(folder).into_iter().flatten().flatten();
    let mut found: Vec<_> = files.filter_map(|file| read_name(file.path())).collect();
    found.sort_by_key(|backup| std::cmp::Reverse(backup.at));
    found
}

fn read_name(path: PathBuf) -> Option<Backup> {
    if path.extension()? != "toml" {
        return None;
    }
    let (at, kind) = path.file_stem()?.to_str()?.split_once('-')?;
    let kind = Kind::ALL.into_iter().find(|known| known.name() == kind)?;
    Some(Backup { at: at.parse().ok()?, kind, path })
}

fn keep_in(folder: &Path, kind: Kind, content: &str, now: u64) -> io::Result<()> {
    let _turn = TURN.lock().unwrap_or_else(PoisonError::into_inner);
    if settings::whole(content).is_none() {
        return Ok(());
    }
    let known = all_in(folder);
    let last = known.iter().find(|backup| kind != Kind::Steady || backup.kind == kind);
    let is_same = last.is_some_and(|last| fs::read_to_string(&last.path).is_ok_and(|used| used == content));
    if is_same {
        return Ok(());
    }
    safe_file::write(&folder.join(format!("{now}-{}.toml", kind.name())), content)?;
    let known = all_in(folder);
    let steady = known.iter().position(|backup| backup.kind == Kind::Steady);
    for (place, old) in known.iter().enumerate().skip(MOST) {
        if steady != Some(place) {
            let _ = fs::remove_file(&old.path);
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn content(length: u32) -> String {
        let mut settings = Settings::default();
        settings.tools.video.countdown = length;
        settings.written().unwrap_or_default()
    }

    #[test]
    fn the_newest_backups_and_the_last_steady_one_are_kept() {
        let folder = std::env::temp_dir().join(format!("yncorkit-backup-{}", std::process::id()));
        let _ = fs::remove_dir_all(&folder);
        let keep = |kind, number| keep_in(&folder, kind, &content(number), u64::from(number)).is_ok();
        assert!(keep(Kind::Steady, 1) && keep(Kind::Steady, 2));
        assert!((3..20).all(|number| keep(Kind::Risk, number)));
        let found = all_in(&folder);
        assert_eq!(found.len(), MOST + 1);
        assert_eq!(found[0].at, 19);
        assert_eq!(found.last().map(|backup| (backup.kind, backup.at)), Some((Kind::Steady, 2)));
        assert!(found[0].settings().is_some_and(|used| used.tools.video.countdown == 19));
        let _ = fs::remove_dir_all(&folder);
    }

    #[test]
    fn a_broken_or_known_content_is_not_kept() {
        let folder = std::env::temp_dir().join(format!("yncorkit-backup-same-{}", std::process::id()));
        let _ = fs::remove_dir_all(&folder);
        assert!(keep_in(&folder, Kind::Steady, "language = 5", 1).is_ok());
        assert!(all_in(&folder).is_empty());
        assert!(keep_in(&folder, Kind::Steady, &content(1), 2).is_ok());
        assert!(keep_in(&folder, Kind::Steady, &content(1), 3).is_ok());
        assert_eq!(all_in(&folder).len(), 1);
        let _ = fs::remove_dir_all(&folder);
    }
}
