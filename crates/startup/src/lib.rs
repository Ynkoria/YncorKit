mod command;
mod usage;

pub use usage::{Impact, Usage};

use command::program_of;
use std::cmp::Reverse;
use std::path::{Path, PathBuf};
use usage::Reach;
use yncorkit_platform::startup::{Entry, Source, description, entries};
use yncorkit_platform::{folders, process};

pub const SETTINGS_PAGE: &str = "ms-settings:startupapps";

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StartupApp {
    pub name: String,
    pub enabled: bool,
    pub usage: Option<Usage>,
}

pub fn startup_apps() -> Vec<StartupApp> {
    let processes = process::running();
    let shared = shared_folders();
    let mut apps: Vec<_> = entries()
        .into_iter()
        .map(|entry| {
            let (name, reach) = identify(entry.clone(), &shared);
            StartupApp {
                usage: reach.and_then(|reach| Usage::of(&reach, &processes)),
                enabled: entry.enabled,
                name,
            }
        })
        .collect();
    apps.sort_by_key(|app| {
        let usage = app.usage.map(|usage| (usage.impact(), usage.memory));
        (Reverse(app.enabled), Reverse(usage), app.name.to_lowercase())
    });
    apps.dedup();
    apps
}

fn identify(entry: Entry, shared: &[PathBuf]) -> (String, Option<Reach>) {
    let program = match entry.source {
        Source::Package(package) => return (entry.name, Some(Reach::Folder(package.folder))),
        Source::Command(command) => program_of(&command),
        Source::File(path) => Some(path),
    };
    let Some(program) = program else {
        return (entry.name, None);
    };
    let name = if is_updater(&program) { None } else { description(&program) };
    (name.unwrap_or(entry.name), Some(Reach::new(program, shared)))
}

fn is_updater(program: &Path) -> bool {
    program.file_name().is_some_and(|name| name.eq_ignore_ascii_case("update.exe"))
}

fn shared_folders() -> Vec<PathBuf> {
    let windows = folders::windows().into_iter();
    windows.chain(folders::programs()).chain(folders::local()).chain(folders::roaming()).collect()
}
