use crate::Error;
use crate::manifest::{Manifest, Version, is_valid_id};
use crate::package::{Files, self};
use yncorkit_cleanup::{Place, Plan};

const LANGUAGE_FOLDER: &str = "locales/";
const FALLBACK_LANGUAGE: &str = "locales/en.toml";

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Plugin {
    pub manifest: Manifest,
    pub cleanup: Plan,
    pub icon: Vec<u8>,
    pub built_in: bool,
    languages: Vec<(String, String)>,
}

impl Plugin {
    pub fn from_package(data: &[u8], keys: &[&str]) -> Result<Self, Error> {
        Self::from_files(package::read(data, keys)?, false)
    }

    pub fn from_files(mut files: Files, built_in: bool) -> Result<Self, Error> {
        let manifest: Manifest = take_text(&mut files, "plugin.toml")
            .and_then(|content| toml::from_str(&content).ok())
            .ok_or(Error::BadContent)?;
        if Version::of_app().is_none_or(|version| manifest.needs_app > version) {
            return Err(Error::NeedsNewerApp);
        }
        let cleanup = take_text(&mut files, "cleanup.toml")
            .and_then(|content| Plan::parse(&content))
            .ok_or(Error::BadContent)?;
        let icon = files.remove("icon.svg").ok_or(Error::BadContent)?;
        let has_fallback = files.contains_key(FALLBACK_LANGUAGE);
        let languages = files
            .into_iter()
            .map(|(name, content)| {
                let code = name.strip_prefix(LANGUAGE_FOLDER)?.strip_suffix(".toml")?;
                let content = String::from_utf8(content).ok()?;
                content.parse::<toml::Table>().ok()?;
                Some((code.to_owned(), content))
            })
            .collect::<Option<Vec<_>>>()
            .ok_or(Error::BadContent)?;
        let valid = has_fallback
            && is_valid_id(&manifest.id)
            && sorted(cleanup.places()) == sorted(manifest.places.iter().copied());
        valid
            .then_some(Self {
                manifest,
                cleanup,
                icon,
                built_in,
                languages,
            })
            .ok_or(Error::BadContent)
    }

    pub fn texts(&self, language: &str) -> &str {
        self.languages
            .iter()
            .find(|(code, _)| code == language)
            .map(|(_, content)| content.as_str())
            .unwrap_or_default()
    }
}

fn take_text(files: &mut Files, name: &str) -> Option<String> {
    String::from_utf8(files.remove(name)?).ok()
}

fn sorted(places: impl Iterator<Item = Place>) -> Vec<Place> {
    let mut places: Vec<_> = places.collect();
    places.sort();
    places
}

#[cfg(test)]
mod tests;
