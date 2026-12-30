use crate::{folders, time};
use std::fmt::Arguments;
use std::fs::{self, OpenOptions};
use std::io::{self, Write};
use std::panic::{self, Location};
use std::path::{Path, PathBuf};
use std::sync::Mutex;

const FILE_NAME: &str = "problems.log";
const CRASH_NAME: &str = "closed-unexpectedly";
const BAR_CRASH_NAME: &str = "taskbar-closed-unexpectedly";
const LARGEST: usize = 64 * 1024;

static LAST: Mutex<String> = Mutex::new(String::new());

pub fn file() -> Option<PathBuf> {
    Some(folders::app_data().ok()?.join(FILE_NAME)).filter(|path| path.is_file())
}

pub fn note(text: Arguments) {
    let text = text.to_string();
    if cfg!(debug_assertions) {
        eprintln!("{text}");
    }
    let Ok(mut last) = LAST.try_lock() else {
        return;
    };
    if *last == text {
        return;
    }
    if let Ok(folder) = folders::app_data() {
        let _ = add(&folder, &text);
    }
    *last = text;
}

pub fn watch_crashes() {
    panic::set_hook(Box::new(|details| {
        let place = details.location().map(place).unwrap_or_default();
        note(format_args!("Closed unexpectedly at {place}"));
        leave_mark(CRASH_NAME, &place);
    }));
}

pub fn note_crashes() {
    panic::set_hook(Box::new(|details| {
        let place = details.location().map(place).unwrap_or_default();
        note(format_args!("The taskbar closed unexpectedly at {place}"));
        leave_mark(BAR_CRASH_NAME, &place);
    }));
}

fn leave_mark(name: &str, place: &str) {
    if let Ok(folder) = folders::app_data() {
        let _ = fs::write(folder.join(name), place);
    }
}

pub fn take_crash() -> Option<String> {
    take_mark(CRASH_NAME)
}

pub fn take_bar_crash() -> Option<String> {
    take_mark(BAR_CRASH_NAME)
}

fn take_mark(name: &str) -> Option<String> {
    let path = folders::app_data().ok()?.join(name);
    let place = fs::read_to_string(&path).unwrap_or_default();
    fs::remove_file(path).ok().map(|()| place)
}

fn place(location: &Location) -> String {
    let parts: Vec<_> = location.file().split(['/', '\\']).collect();
    let source = parts.iter().rposition(|part| *part == "src").unwrap_or(parts.len() - 1);
    format!("{}:{}", parts[source.saturating_sub(1)..].join("/"), location.line())
}

fn add(folder: &Path, text: &str) -> io::Result<()> {
    fs::create_dir_all(folder)?;
    let path = folder.join(FILE_NAME);
    shorten(&path)?;
    let now = time::now();
    let clock = format!("{} {:02}:{:02}:{:02}", now.date(), now.hour, now.minute, now.second);
    let version = env!("CARGO_PKG_VERSION");
    let mut file = OpenOptions::new().create(true).append(true).open(path)?;
    writeln!(file, "{clock} {version} {}", text.replace(['\r', '\n'], " "))
}

fn shorten(path: &Path) -> io::Result<()> {
    if fs::metadata(path).map_or(0, |data| data.len()) < LARGEST as u64 {
        return Ok(());
    }
    let content = fs::read(path)?;
    let rest = &content[content.len().saturating_sub(LARGEST / 2)..];
    let start = rest.iter().position(|byte| *byte == b'\n').map_or(0, |end| end + 1);
    fs::write(path, &rest[start..])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_file_stays_small_and_keeps_the_newest_lines() {
        let folder = std::env::temp_dir().join(format!("yncorkit-journal-{}", std::process::id()));
        for number in 0..900 {
            assert!(add(&folder, &format!("{number} {}", "x".repeat(90))).is_ok());
        }
        let content = fs::read_to_string(folder.join(FILE_NAME)).unwrap_or_default();
        assert!(content.len() < LARGEST + 200);
        assert!(content.lines().last().is_some_and(|line| line.contains(" 899 x")));
        assert!(content.lines().all(|line| line.starts_with("20")));
        let _ = fs::remove_dir_all(&folder);
    }

    #[test]
    fn a_place_has_no_folders_of_the_builder() {
        let place = place(Location::caller());
        assert!(place.starts_with("platform/src/journal.rs:"), "{place}");
    }
}
