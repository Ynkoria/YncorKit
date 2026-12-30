use crate::keys::keys;
use crate::manifest::is_valid_id;
use crate::{Error, Plugin};
use std::path::PathBuf;
use std::{fs, io};
use yncorkit_platform::folders::app_data;

include!(concat!(env!("OUT_DIR"), "/plugins.rs"));

pub const EXTENSION: &str = "ynkit";

pub fn load_all() -> Vec<Plugin> {
    let mut plugins = built_in();
    for plugin in installed() {
        match plugins.iter_mut().find(|known| known.manifest.id == plugin.manifest.id) {
            Some(known) if plugin.manifest.version >= known.manifest.version => *known = plugin,
            Some(_) => {}
            None => plugins.push(plugin),
        }
    }
    plugins
}

pub fn install(content: &[u8]) -> Result<(), Error> {
    let plugin = Plugin::from_package(content, &keys())?;
    let newer = load_all().into_iter().any(|known| {
        known.manifest.id == plugin.manifest.id && known.manifest.version > plugin.manifest.version
    });
    if newer {
        return Err(Error::Older);
    }
    save(&plugin.manifest.id, content).map_err(|_| Error::Unreadable)
}

pub fn remove(id: &str) -> io::Result<()> {
    fs::remove_file(path(id)?)
}

fn save(id: &str, content: &[u8]) -> io::Result<()> {
    fs::create_dir_all(folder()?)?;
    let path = path(id)?;
    let unfinished = path.with_extension("new");
    fs::write(&unfinished, content)?;
    fs::rename(unfinished, path)
}

pub fn built_in() -> Vec<Plugin> {
    let files = BUILT_IN.iter().map(|files| {
        let files = files.iter().map(|(name, content)| ((*name).to_owned(), content.to_vec()));
        files.collect()
    });
    files.filter_map(|files| Plugin::from_files(files, true).ok()).collect()
}

fn installed() -> Vec<Plugin> {
    let entries = folder().and_then(fs::read_dir).into_iter().flatten().flatten();
    let paths = entries.map(|entry| entry.path());
    paths
        .filter(|path| path.extension().is_some_and(|extension| extension == EXTENSION))
        .filter_map(|path| Some(crate::open(&path).ok()?.0))
        .collect()
}

fn folder() -> io::Result<PathBuf> {
    Ok(app_data()?.join("plugins"))
}

fn path(id: &str) -> io::Result<PathBuf> {
    if !is_valid_id(id) {
        return Err(io::ErrorKind::InvalidInput.into());
    }
    Ok(folder()?.join(id).with_extension(EXTENSION))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_built_in_plugin_loads() {
        assert!(!BUILT_IN.is_empty());
        assert_eq!(built_in().len(), BUILT_IN.len());
    }

    #[test]
    fn ids_cannot_leave_the_plugin_folder() {
        for id in ["", "..", "a/b", "a\\b", "C:", "Name"] {
            assert!(path(id).is_err(), "{id}");
        }
    }
}
