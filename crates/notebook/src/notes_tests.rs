use super::*;

struct Folder(PathBuf);

impl Folder {
    fn new(name: &str) -> Self {
        let path = std::env::temp_dir().join(format!("yncorkit-{name}-{}", std::process::id()));
        assert!(fs::create_dir_all(&path).is_ok());
        Self(path)
    }

    fn texts(&self) -> Vec<String> {
        let days = read_from(&self.0).unwrap_or_default();
        let notes = days.iter().flat_map(|day| {
            day.notes.iter().map(|note| format!("{} {} {}", day.date, note.time, note.text))
        });
        notes.collect()
    }

    fn add(&self, day: u16, hour: u16, text: &str) {
        let time = LocalTime { year: 2026, month: 12, day, hour, minute: 5, second: 0 };
        assert!(add_to(&self.0, text, &time).is_ok());
    }
}

impl Drop for Folder {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

#[test]
fn notes_return_by_day_with_the_newest_first() {
    let folder = Folder::new("order");
    folder.add(22, 9, "süt al");
    folder.add(23, 8, "ilk\n\n  ikinci   satır");
    folder.add(23, 10, "son");
    let expected = [
        "2026-12-23 10:05 son",
        "2026-12-23 08:05 ilk\nikinci satır",
        "2026-12-22 09:05 süt al",
    ];
    assert_eq!(folder.texts(), expected);
}

#[test]
fn removed_notes_return_to_their_place() {
    let folder = Folder::new("remove");
    for (hour, text) in [(8, "bir"), (9, "iki\nüç"), (10, "dört")] {
        folder.add(23, hour, text);
    }
    let before = folder.texts();
    let path = file_of(&folder.0, "2026-12-23");
    let content = fs::read(&path).unwrap_or_default();
    let notes = parse(&String::from_utf8_lossy(&content));
    let mut removed = Vec::new();
    for _ in 0..notes.len() {
        let note = &parse(&fs::read_to_string(&path).unwrap_or_default())[0];
        removed.extend(remove_from(&folder.0, "2026-12-23", note).ok());
    }
    assert_eq!(removed.len(), 3);
    assert!(folder.texts().is_empty());
    for note in removed.iter().rev() {
        assert!(restore_to(&folder.0, note).is_ok());
    }
    assert_eq!(folder.texts(), before);
    assert_eq!(fs::read(&path).unwrap_or_default(), content);
}

#[test]
fn an_edited_note_keeps_its_time_and_neighbours() {
    let folder = Folder::new("edit");
    for (hour, text) in [(8, "bir"), (9, "iki\nüç"), (10, "dört")] {
        folder.add(23, hour, text);
    }
    let path = file_of(&folder.0, "2026-12-23");
    let note = parse(&fs::read_to_string(&path).unwrap_or_default()).remove(1);
    assert!(change_in(&folder.0, "2026-12-23", &note, "yeni\n\n satır  iki").is_ok());
    let expected = ["2026-12-23 10:05 dört", "2026-12-23 09:05 yeni\nsatır iki", "2026-12-23 08:05 bir"];
    assert_eq!(folder.texts(), expected);
    assert!(change_in(&folder.0, "2026-12-23", &note, "geç").is_err());
}

#[test]
fn a_changed_file_is_left_alone() {
    let folder = Folder::new("changed");
    folder.add(23, 8, "eski");
    let path = file_of(&folder.0, "2026-12-23");
    let note = parse(&fs::read_to_string(&path).unwrap_or_default()).remove(0);
    assert!(fs::write(&path, "08:05  yeni\r\n").is_ok());
    assert!(remove_from(&folder.0, "2026-12-23", &note).is_err());
    assert_eq!(folder.texts(), ["2026-12-23 08:05 yeni"]);
}

#[test]
fn lines_written_by_hand_are_kept() {
    let content = "\u{feff}elle yazılan  satır\r\n\r\n09:15  a  b\r\n  \r\n       ayrı";
    let notes = parse(content);
    let notes: Vec<_> = notes.iter().map(|note| (&*note.time, &*note.text)).collect();
    assert_eq!(notes, [("", "elle yazılan  satır"), ("09:15", "a  b"), ("", "ayrı")]);
}
