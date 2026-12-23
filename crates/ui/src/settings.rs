use crate::style::Theme;
use crate::wheel::{ToolOptions, WheelSettings};
use serde::{Deserialize, Serialize};
use std::path::Path;
use std::{fs, io};
use toml::{Table, Value};
use yncorkit_actions::{app_data, safe_file};
use yncorkit_scan::Period;

const FILE_NAME: &str = "settings.toml";
const DAMAGED_NAME: &str = "settings-damaged.toml";

#[derive(Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    pub language: Option<String>,
    pub period: Period,
    pub streaming_mode: bool,
    pub wheel: WheelSettings,
    pub theme: Theme,
    pub tools: ToolOptions,
}

pub struct Loaded {
    pub settings: Settings,
    pub problem: Option<&'static str>,
    pub can_save: bool,
}

impl Settings {
    pub fn load() -> Loaded {
        match app_data() {
            Ok(folder) => load_from(&folder),
            Err(_) => unreadable(),
        }
    }

    pub fn save(&self) -> io::Result<()> {
        self.save_to(&app_data()?)
    }

    fn save_to(&self, folder: &Path) -> io::Result<()> {
        let content = toml::to_string(self).map_err(io::Error::other)?;
        safe_file::write(&folder.join(FILE_NAME), &content)
    }
}

fn load_from(folder: &Path) -> Loaded {
    let path = folder.join(FILE_NAME);
    let content = match fs::read(&path) {
        Ok(content) => String::from_utf8_lossy(&content).into_owned(),
        Err(error) if error.kind() == io::ErrorKind::NotFound => String::new(),
        Err(_) => return unreadable(),
    };
    let (mut settings, is_whole) = read(&content);
    settings.wheel = settings.wheel.repaired();
    settings.theme = settings.theme.repaired();
    let can_save = is_whole || fs::copy(&path, folder.join(DAMAGED_NAME)).is_ok();
    let problem = match (is_whole, can_save) {
        (true, _) => None,
        (_, true) => Some("problem.damaged_settings"),
        _ => Some("problem.unreadable_settings"),
    };
    Loaded { settings, problem, can_save }
}

fn unreadable() -> Loaded {
    Loaded {
        settings: Settings::default(),
        problem: Some("problem.unreadable_settings"),
        can_save: false,
    }
}

fn read(content: &str) -> (Settings, bool) {
    if let Ok(settings) = toml::from_str(content) {
        return (settings, true);
    }
    let Ok(found) = content.parse::<Table>() else {
        return (Settings::default(), false);
    };
    let kept = readable_part(&found, &|table| settings_of(table).is_some());
    (settings_of(&kept).unwrap_or_default(), false)
}

fn settings_of(table: &Table) -> Option<Settings> {
    table.clone().try_into().ok()
}

fn readable_part(found: &Table, fits: &dyn Fn(&Table) -> bool) -> Table {
    let mut kept = Table::new();
    for (name, value) in found {
        let with = |value: Value| {
            let mut table = kept.clone();
            table.insert(name.clone(), value);
            table
        };
        let whole = with(value.clone());
        if fits(&whole) {
            kept = whole;
        } else if let Value::Table(inner) = value {
            let inner = readable_part(inner, &|part| fits(&with(Value::Table(part.clone()))));
            kept = with(Value::Table(inner));
        }
    }
    kept
}

#[cfg(test)]
#[path = "settings_tests.rs"]
mod tests;
