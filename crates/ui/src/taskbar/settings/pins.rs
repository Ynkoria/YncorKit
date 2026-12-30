use crate::wheel::Tool;
use serde::{Deserialize, Serialize};
use std::path::Path;

pub const MOST_PINS: usize = 60;
const MOST_GROUPED: usize = 24;
const LONGEST: usize = 2048;
const LONGEST_NAME: usize = 80;
const SITES: [&str; 2] = ["https://", "http://"];
pub const APPS: &str = "shell:AppsFolder\\";

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Pin {
    Tool(Tool),
    Link(Link),
    Group(Group),
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Link {
    pub name: String,
    pub target: String,
    pub program: Option<String>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Group {
    pub name: String,
    pub links: Vec<Link>,
}

impl Link {
    pub fn to_file(path: &Path) -> Option<Self> {
        if !path.is_absolute() {
            return None;
        }
        let name = path.file_stem().or(path.file_name()).map_or_else(
            || path.to_string_lossy().into_owned(),
            |name| name.to_string_lossy().into_owned(),
        );
        Some(Self { name: short(&name), target: path.to_str()?.to_owned(), program: None })
    }

    pub fn to_site(written: &str) -> Option<Self> {
        let written = written.trim();
        let lower = written.to_ascii_lowercase();
        let has_start = SITES.iter().any(|start| lower.starts_with(start));
        if !has_start && lower.contains("://") {
            return None;
        }
        let target = if has_start { written.to_owned() } else { format!("https://{written}") };
        let rest = target.split_once("://")?.1;
        let host = rest.split(['/', '?', '#']).next()?.rsplit('@').next()?;
        let is_likely = host.contains('.')
            && !host.starts_with('.')
            && !host.ends_with('.')
            && !target.chars().any(|letter| letter.is_whitespace() || letter.is_control() || letter == '"');
        let name = host.strip_prefix("www.").unwrap_or(host);
        is_likely.then(|| Self { name: short(name), target: target.clone(), program: None })
    }

    pub fn is_site(&self) -> bool {
        let target = self.target.to_ascii_lowercase();
        SITES.iter().any(|start| target.starts_with(start))
    }

    pub fn is_app(&self) -> bool {
        self.target.starts_with(APPS)
    }

    pub fn is_missing(&self) -> bool {
        !self.is_site() && !self.is_app() && !Path::new(&self.target).exists()
    }

    fn is_safe(&self) -> bool {
        self.target.len() <= LONGEST
            && !self.target.contains('\0')
            && (self.is_site() || self.is_app() || Path::new(&self.target).is_absolute())
    }

    pub fn stem(&self) -> Option<String> {
        let program = self.program.as_deref().unwrap_or(&self.target);
        let path = Path::new(program);
        let is_program = path.extension().is_some_and(|kind| kind.eq_ignore_ascii_case("exe"));
        is_program.then(|| path.file_stem().map(|stem| stem.to_string_lossy().to_lowercase()))?
    }
}

fn short(name: &str) -> String {
    name.chars().take(LONGEST_NAME).collect()
}

pub fn repaired(pins: Vec<Pin>) -> Vec<Pin> {
    let mut kept = Vec::new();
    for pin in pins {
        let pin = match pin {
            Pin::Link(link) if !link.is_safe() => continue,
            Pin::Group(mut group) => {
                group.links.retain(Link::is_safe);
                group.links.truncate(MOST_GROUPED);
                group.name = short(&group.name);
                Pin::Group(group)
            }
            pin => pin,
        };
        if matches!(pin, Pin::Group(_)) || !kept.contains(&pin) {
            kept.push(pin);
        }
    }
    kept.truncate(MOST_PINS);
    kept
}

pub fn usual() -> Vec<Pin> {
    [Tool::Screenshot, Tool::ColorPicker, Tool::Calculator, Tool::QuickNote, Tool::Settings]
        .map(Pin::Tool)
        .to_vec()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_web_sites_are_taken_as_sites() {
        let target = |written: &str| Link::to_site(written).map(|link| (link.name, link.target));
        let site = |name: &str, target: &str| Some((name.to_owned(), target.to_owned()));
        assert_eq!(target("youtube.com"), site("youtube.com", "https://youtube.com"));
        assert_eq!(target(" https://www.a.com/b?c=1 "), site("a.com", "https://www.a.com/b?c=1"));
        for wrong in ["", "hello", "file://c:/x.exe", "javascript://a.b", "a b.com", "a.com\" /x"] {
            assert_eq!(target(wrong), None, "{wrong}");
        }
    }

    #[test]
    fn unsafe_and_repeated_pins_are_left_out() {
        let link = |target: &str| {
            Pin::Link(Link { target: target.to_owned(), ..Link::default() })
        };
        let pins = vec![
            link("calc.exe"),
            link("C:\\a.exe"),
            link("C:\\a.exe"),
            link("ms-settings:display"),
            link("https://a.com"),
            link("shell:AppsFolder\\x!App"),
            Pin::Tool(Tool::Ruler),
            Pin::Tool(Tool::Ruler),
        ];
        assert_eq!(repaired(pins).len(), 4);
    }

    #[test]
    fn the_program_of_a_shortcut_is_known() {
        let mut link = Link { target: "C:\\Menu\\Chrome.lnk".to_owned(), ..Link::default() };
        assert_eq!(link.stem(), None);
        link.program = Some("C:\\Chrome\\Chrome.exe".to_owned());
        assert_eq!(link.stem().as_deref(), Some("chrome"));
    }
}
