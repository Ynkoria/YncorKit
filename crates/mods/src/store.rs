use crate::{Mod, read, write};
use std::fs::{self, File};
use std::io::{self, Read};
use std::path::{Path, PathBuf};
use yncorkit_platform::account::{lock, unlock};
use yncorkit_platform::file::FoundFile;
use yncorkit_platform::folders::app_data;
use yncorkit_platform::recycle_bin;
use yncorkit_plugins::EXTENSION;
use yncorkit_plugins::package::MAX_SIZE;

const OFF: u8 = 0;
const ON: u8 = 1;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Saved {
    pub path: PathBuf,
    pub content: Mod,
    pub active: bool,
}

pub fn load_all() -> Vec<Saved> {
    folder().map(|folder| load_from(&folder)).unwrap_or_default()
}

pub fn save(made: &Mod, path: Option<PathBuf>) -> io::Result<PathBuf> {
    save_to(&folder()?, made, path, false)
}

pub fn set_active(saved: &Saved, active: bool) -> io::Result<()> {
    save_to(&folder()?, &saved.content, Some(saved.path.clone()), active).map(|_| ())
}

pub fn remove(path: &Path) -> io::Result<()> {
    let details = fs::metadata(path)?;
    let file =
        FoundFile { path: path.to_owned(), size: details.len(), modified: details.modified()? };
    match recycle_bin::send(&file, &folder()?) {
        Ok(_) => Ok(()),
        Err(reason) => Err(io::Error::other(format!("{reason:?}"))),
    }
}

fn folder() -> io::Result<PathBuf> {
    Ok(app_data()?.join("mods"))
}

fn load_from(folder: &Path) -> Vec<Saved> {
    let entries = fs::read_dir(folder).into_iter().flatten().flatten();
    let paths = entries.map(|entry| entry.path());
    let paths = paths.filter(|path| path.extension().is_some_and(|kind| kind == EXTENSION));
    let mut found: Vec<_> =
        paths.filter_map(open).collect();
    found.sort_by_key(|saved| saved.content.name.to_lowercase());
    found
}

fn open(path: PathBuf) -> Option<Saved> {
    let mut data = Vec::new();
    File::open(&path).ok()?.take(MAX_SIZE as u64 + 1).read_to_end(&mut data).ok()?;
    let opened = unlock(&data).ok()?;
    let (active, content) = opened.split_first()?;
    Some(Saved { content: read(content).ok()?, active: *active == ON, path })
}

fn save_to(
    folder: &Path,
    made: &Mod,
    path: Option<PathBuf>,
    active: bool,
) -> io::Result<PathBuf> {
    fs::create_dir_all(folder)?;
    let mut content = write(made).ok_or(io::ErrorKind::InvalidData)?;
    content.insert(0, if active { ON } else { OFF });
    let content = lock(&content).map_err(io::Error::other)?;
    let path = path.unwrap_or_else(|| free_path(folder, &made.name));
    let draft = path.with_extension("tmp");
    fs::write(&draft, content)?;
    fs::rename(draft, &path)?;
    Ok(path)
}

fn free_path(folder: &Path, name: &str) -> PathBuf {
    let letters = name.chars().map(|letter| if letter.is_alphanumeric() { letter } else { ' ' });
    let words: String = letters.collect();
    let words = words.split_whitespace().collect::<Vec<_>>().join("-");
    let name = format!("mod-{words}");
    let name = name.trim_end_matches('-');
    let numbered = |number: usize| match number {
        1 => folder.join(format!("{name}.{EXTENSION}")),
        _ => folder.join(format!("{name}-{number}.{EXTENSION}")),
    };
    (1..).map(numbered).find(|path| !path.exists()).unwrap_or_else(|| numbered(1))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Start;

    #[test]
    fn mods_are_saved_beside_each_other_and_read_back() {
        let folder = std::env::temp_dir().join(format!("yncorkit-mods-{}", std::process::id()));
        let made = |name: &str| Mod {
            name: name.to_owned(),
            start: Start::Wheel,
            steps: vec![crate::Step::Mute],
        };
        let first = save_to(&folder, &made("../CON: a?"), None, false).unwrap_or_default();
        let second = save_to(&folder, &made("../CON: a?"), None, false).unwrap_or_default();
        assert_eq!(first, folder.join("mod-CON-a.ynkit"));
        assert_eq!(second, folder.join("mod-CON-a-2.ynkit"));
        assert_eq!(save_to(&folder, &made("b"), Some(first.clone()), true).ok(), Some(first));
        let plain = write(&made("c")).unwrap_or_default();
        assert!(fs::write(folder.join("mod-c.ynkit"), plain).is_ok());
        let found = load_from(&folder).into_iter();
        let found: Vec<_> = found.map(|saved| (saved.content.name, saved.active)).collect();
        assert_eq!(found, [("../CON: a?".to_owned(), false), ("b".to_owned(), true)]);
        let _ = fs::remove_dir_all(&folder);
    }
}
