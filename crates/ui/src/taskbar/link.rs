use super::settings::{BarSettings, Pin};
use crate::style::Theme;
use crate::wheel::Tool;
use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};
use std::io::{BufRead, Write};

pub const ARGUMENT: &str = "--bar";
const LINE: char = '\u{1e}';
const LONGEST: u64 = 4 * 1024 * 1024;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Look {
    pub settings: BarSettings,
    pub theme: Theme,
    pub language: String,
    pub is_streaming: bool,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Work {
    pub film: Option<u64>,
    pub is_paused: bool,
    pub stopwatch: Option<u64>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Word {
    Look(Box<Look>),
    Work(Work),
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Wish {
    Close,
    OpenSettings,
    OpenApp,
    OpenWheel,
    Tool(Tool),
    Pin(Vec<String>),
    Put { pin: Box<Pin>, at: usize },
    Move { from: usize, to: usize },
    Join { from: usize, to: usize },
    Remove(usize),
    Style(String),
    Above(String),
    StopFilm,
    PauseFilm,
}

#[derive(Serialize)]
struct Sent<'a, T> {
    word: &'a T,
}

#[derive(Deserialize)]
struct Got<T> {
    word: T,
}

pub fn write<T: Serialize>(target: &mut impl Write, word: &T) -> bool {
    let Ok(text) = toml::to_string(&Sent { word }) else {
        return false;
    };
    let line = text.replace('\n', &LINE.to_string());
    writeln!(target, "{line}").and_then(|()| target.flush()).is_ok()
}

pub fn read<T: DeserializeOwned>(source: impl BufRead, mut got: impl FnMut(T)) {
    let mut source = source;
    loop {
        let mut line = String::new();
        match std::io::Read::take(&mut source, LONGEST).read_line(&mut line) {
            Ok(0) | Err(_) => return,
            Ok(_) => {}
        }
        let text = line.trim_end_matches(['\r', '\n']).replace(LINE, "\n");
        if let Ok(Got { word }) = toml::from_str(&text) {
            got(word);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::taskbar::settings::{Link, Ready};

    #[test]
    fn words_arrive_as_they_were_sent() {
        let mut settings = BarSettings { enabled: true, ..BarSettings::default() };
        settings.style = Ready::Rose.style();
        let name = "two\nlines \"and\" ' marks".to_owned();
        settings.pins.push(Pin::Link(Link { name, target: "C:\\a b\\c.exe".into(), program: None }));
        let look = Look { settings, theme: Theme::default(), language: "tr".into(), is_streaming: false };
        let work = Work { film: Some(61), is_paused: true, stopwatch: None };
        let words = [Word::Look(Box::new(look)), Word::Work(work), Word::Work(Work::default())];
        let mut sent = Vec::new();
        assert!(words.iter().all(|word| write(&mut sent, word)));
        assert_eq!(sent.iter().filter(|byte| **byte == b'\n').count(), words.len());
        let mut got = Vec::new();
        read(sent.as_slice(), |word: Word| got.push(word));
        assert_eq!(got, words);
    }

    #[test]
    fn wishes_arrive_and_broken_lines_are_left_out() {
        let wishes = [
            Wish::Close,
            Wish::Tool(Tool::Ruler),
            Wish::Pin(vec!["C:\\a.lnk".into()]),
            Wish::Move { from: 2, to: 0 },
            Wish::Put { pin: Box::new(Pin::Tool(Tool::Sound)), at: 1 },
        ];
        let mut sent = b"what is this\n".to_vec();
        assert!(wishes.iter().all(|wish| write(&mut sent, wish)));
        let mut got = Vec::new();
        read(sent.as_slice(), |wish: Wish| got.push(wish));
        assert_eq!(got, wishes);
    }
}
