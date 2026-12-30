mod package;
mod program;
mod shortcut;

pub use package::Package;
pub use program::{description, expand};

use crate::com::ComSession;
use crate::folders;
use crate::registry::{Value, View, number, folders as subfolders, values};
use std::collections::HashMap;
use std::path::PathBuf;
use windows::Win32::System::Com::COINIT_APARTMENTTHREADED;
use windows::Win32::System::Registry::{HKEY, HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE};

const RUN: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Run";
const APPROVED: &str =
    "Software\\Microsoft\\Windows\\CurrentVersion\\Explorer\\StartupApproved";
const PACKAGES: &str = "Software\\Classes\\Local Settings\\Software\\Microsoft\\Windows\\CurrentVersion\\AppModel\\SystemAppData";
const ENABLED: u32 = 2;
const ENABLED_BY_POLICY: u32 = 4;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Source {
    Command(String),
    File(PathBuf),
    Package(Package),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Entry {
    pub name: String,
    pub enabled: bool,
    pub source: Source,
}

pub fn entries() -> Vec<Entry> {
    let _com = ComSession::open(COINIT_APARTMENTTHREADED);
    let mut entries = commands(HKEY_CURRENT_USER, View::Wide, "Run");
    entries.extend(commands(HKEY_LOCAL_MACHINE, View::Wide, "Run"));
    entries.extend(commands(HKEY_LOCAL_MACHINE, View::Narrow, "Run32"));
    entries.extend(files(folders::startup(), HKEY_CURRENT_USER));
    entries.extend(files(folders::common_startup(), HKEY_LOCAL_MACHINE));
    entries.extend(packages());
    entries
}

fn commands(key: HKEY, view: View, approved: &str) -> Vec<Entry> {
    let approved = approvals(key, approved);
    values(key, RUN, view)
        .into_iter()
        .filter_map(|value| {
            let command = value.text().filter(|command| !command.trim().is_empty())?;
            Some(Entry {
                enabled: is_enabled(&approved, &value.name),
                name: value.name,
                source: Source::Command(command),
            })
        })
        .collect()
}

fn files(folder: crate::Result<PathBuf>, key: HKEY) -> Vec<Entry> {
    let approved = approvals(key, "StartupFolder");
    let files = folder.ok().and_then(|folder| folder.read_dir().ok());
    files
        .into_iter()
        .flatten()
        .flatten()
        .filter_map(|file| {
            let path = file.path();
            let file_name = file.file_name().to_string_lossy().into_owned();
            if !path.is_file() || file_name.eq_ignore_ascii_case("desktop.ini") {
                return None;
            }
            Some(Entry {
                enabled: is_enabled(&approved, &file_name),
                name: path.file_stem()?.to_string_lossy().into_owned(),
                source: Source::File(shortcut::target(&path).unwrap_or(path)),
            })
        })
        .collect()
}

fn packages() -> Vec<Entry> {
    let mut entries = Vec::new();
    for family in subfolders(HKEY_CURRENT_USER, PACKAGES) {
        let folder = format!("{PACKAGES}\\{family}");
        let states = subfolders(HKEY_CURRENT_USER, &folder).into_iter().filter_map(|task| {
            let task = format!("{folder}\\{task}");
            number(HKEY_CURRENT_USER, &task, "UserEnabledStartupOnce")?;
            number(HKEY_CURRENT_USER, &task, "State")
        });
        let states: Vec<_> = states.collect();
        if let Some(package) = (!states.is_empty()).then(|| Package::find(&family)).flatten() {
            entries.push(Entry {
                name: package.name.clone(),
                enabled: states.iter().any(|state| [ENABLED, ENABLED_BY_POLICY].contains(state)),
                source: Source::Package(package),
            });
        }
    }
    entries
}

fn approvals(key: HKEY, name: &str) -> HashMap<String, Value> {
    let values = values(key, &format!("{APPROVED}\\{name}"), View::Wide);
    values.into_iter().map(|value| (value.name.to_lowercase(), value)).collect()
}

fn is_enabled(approvals: &HashMap<String, Value>, name: &str) -> bool {
    let state = approvals.get(&name.to_lowercase()).and_then(|value| value.data.first());
    state.is_none_or(|state| state % 2 == 0)
}
