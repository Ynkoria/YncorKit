use std::fs::{OpenOptions, self};
use std::io::{ErrorKind, Write, self};
use std::ops::Range;
use std::path::{Path, PathBuf};
use yncorkit_platform::folders;
use yncorkit_platform::safe_file::write;
use yncorkit_platform::time::{LocalTime, now};

const GAP: &str = "  ";
const INDENT: &str = "       ";

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Note {
    pub time: String,
    pub text: String,
    lines: Range<usize>,
}

#[derive(Debug, PartialEq, Eq)]
pub struct Day {
    pub date: String,
    pub notes: Vec<Note>,
}

pub struct RemovedNote {
    date: String,
    line: usize,
    content: String,
}

pub fn notes_folder() -> io::Result<PathBuf> {
    let folder = folders::app_data().map_err(io::Error::other)?.join("notes");
    fs::create_dir_all(&folder)?;
    Ok(folder)
}

pub fn add_note(text: &str) -> io::Result<()> {
    add_to(&notes_folder()?, text, &now())
}

pub fn notes() -> io::Result<Vec<Day>> {
    read_from(&notes_folder()?)
}

pub fn remove_note(date: &str, note: &Note) -> io::Result<RemovedNote> {
    remove_from(&notes_folder()?, date, note)
}

pub fn change_note(date: &str, note: &Note, text: &str) -> io::Result<()> {
    change_in(&notes_folder()?, date, note, text)
}

pub fn restore_note(removed: &RemovedNote) -> io::Result<()> {
    restore_to(&notes_folder()?, removed)
}

fn add_to(folder: &Path, text: &str, time: &LocalTime) -> io::Result<()> {
    let path = file_of(folder, &time.date());
    let mut file = OpenOptions::new().create(true).append(true).open(path)?;
    let line = written(&format!("{:02}:{:02}", time.hour, time.minute), text);
    file.write_all(line.as_bytes())?;
    file.sync_all()
}

fn written(time: &str, text: &str) -> String {
    let lines = text.lines().map(|line| line.split_whitespace().collect::<Vec<_>>().join(" "));
    let lines: Vec<_> = lines.filter(|line| !line.is_empty()).collect();
    if time.is_empty() {
        format!("{}\r\n", lines.join(" "))
    } else {
        format!("{time}{GAP}{}\r\n", lines.join(&format!("\r\n{INDENT}")))
    }
}

fn read_from(folder: &Path) -> io::Result<Vec<Day>> {
    let mut days = Vec::new();
    for entry in fs::read_dir(folder)? {
        let path = entry?.path();
        if path.extension().is_none_or(|extension| extension != "txt") {
            continue;
        }
        let content = String::from_utf8_lossy(&fs::read(&path)?).into_owned();
        let mut notes = parse(&content);
        notes.reverse();
        if !notes.is_empty() {
            let date = path.file_stem().unwrap_or_default().to_string_lossy();
            days.push(Day { date: date.into_owned(), notes });
        }
    }
    days.sort_by(|first, second| second.date.cmp(&first.date));
    Ok(days)
}

fn remove_from(folder: &Path, date: &str, note: &Note) -> io::Result<RemovedNote> {
    let (path, content, Range { start, end }) = find_in(folder, date, note)?;
    write(&path, &format!("{}{}", &content[..start], &content[end..]))?;
    Ok(RemovedNote {
        date: date.to_owned(),
        line: note.lines.start,
        content: content[start..end].to_owned(),
    })
}

fn change_in(folder: &Path, date: &str, note: &Note, text: &str) -> io::Result<()> {
    let (path, content, Range { start, end }) = find_in(folder, date, note)?;
    write(&path, &format!("{}{}{}", &content[..start], written(&note.time, text), &content[end..]))
}

fn find_in(folder: &Path, date: &str, note: &Note) -> io::Result<(PathBuf, String, Range<usize>)> {
    let path = file_of(folder, date);
    let content = fs::read_to_string(&path)?;
    if !parse(&content).contains(note) {
        return Err(ErrorKind::NotFound.into());
    }
    let lines: Vec<_> = content.split_inclusive('\n').collect();
    let place = |line: usize| lines.iter().take(line).map(|line| line.len()).sum::<usize>();
    let range = place(note.lines.start)..place(note.lines.end);
    Ok((path, content, range))
}

fn restore_to(folder: &Path, removed: &RemovedNote) -> io::Result<()> {
    let path = file_of(folder, &removed.date);
    let content = match fs::read_to_string(&path) {
        Ok(content) => content,
        Err(error) if error.kind() == ErrorKind::NotFound => String::new(),
        Err(error) => return Err(error),
    };
    let mut lines: Vec<_> = content.split_inclusive('\n').map(end_line).collect();
    lines.insert(removed.line.min(lines.len()), end_line(&removed.content));
    write(&path, &lines.concat())
}

fn end_line(line: &str) -> String {
    let end = if line.ends_with('\n') { "" } else { "\r\n" };
    format!("{line}{end}")
}

fn file_of(folder: &Path, date: &str) -> PathBuf {
    folder.join(format!("{date}.txt"))
}

fn parse(content: &str) -> Vec<Note> {
    let mut notes: Vec<Note> = Vec::new();
    for (number, line) in content.lines().enumerate() {
        let line = line.trim_start_matches('\u{feff}');
        let text = line.trim();
        if text.is_empty() {
            continue;
        }
        let last = notes.last_mut().filter(|note| note.lines.end == number && !note.time.is_empty());
        if let Some(note) = last.filter(|_| line.starts_with(INDENT)) {
            note.text = format!("{}\n{text}", note.text);
            note.lines.end = number + 1;
            continue;
        }
        let (time, text) = match line.split_once(GAP) {
            Some((time, text)) if time.len() == 5 && time.contains(':') => (time, text.trim()),
            _ => ("", text),
        };
        if !text.is_empty() {
            notes.push(Note {
                time: time.to_owned(),
                text: text.to_owned(),
                lines: number..number + 1,
            });
        }
    }
    notes
}

#[cfg(test)]
#[path = "notes_tests.rs"]
mod tests;
