mod date;
mod number;
mod problem;

pub use date::{format_date, format_time};
pub use number::{format_count, format_number, format_size};

use gpui::SharedString;
use problem::ProblemTexts;
pub use problem::ProblemText;
use std::collections::HashMap;
use std::sync::Arc;
use yncorkit_plugins::Plugin;
use yncorkit_scan::preferred_language;

include!(concat!(env!("OUT_DIR"), "/languages.rs"));

const FALLBACK: &str = "en";

type Texts = HashMap<String, SharedString>;
type BuiltIn = &'static [(&'static str, &'static str)];

pub struct Translation {
    pub selected: &'static str,
    texts: BuiltIn,
    fallback: BuiltIn,
    plugin_texts: Texts,
    plugin_fallback: Texts,
    problems: ProblemTexts,
}

impl Translation {
    pub fn choose(saved: Option<&str>) -> Self {
        let system = || preferred_language().ok().and_then(|name| supported(&name));
        Self::new(saved.and_then(supported).or_else(system).unwrap_or(FALLBACK))
    }

    pub fn new(selected: &'static str) -> Self {
        Self {
            selected,
            texts: built_in(selected),
            fallback: built_in(FALLBACK),
            plugin_texts: Texts::new(),
            plugin_fallback: Texts::new(),
            problems: ProblemTexts::default(),
        }
    }

    pub fn add_plugins(&mut self, plugins: &[Arc<Plugin>]) {
        for plugin in plugins {
            let section = format!("plugin.{}", plugin.manifest.id);
            add(&mut self.plugin_texts, &section, plugin.texts(self.selected));
            add(&mut self.plugin_fallback, &section, plugin.texts(FALLBACK));
        }
    }

    pub fn capitals(&self, text: &str) -> String {
        if self.selected == "tr" {
            text.replace('i', "İ").to_uppercase()
        } else {
            text.to_uppercase()
        }
    }

    pub fn get(&self, name: &str) -> SharedString {
        let built_in = |texts| find_text(texts, name).map(SharedString::from);
        built_in(self.texts)
            .or_else(|| self.plugin_texts.get(name).cloned())
            .or_else(|| built_in(self.fallback))
            .or_else(|| self.plugin_fallback.get(name).cloned())
            .unwrap_or_else(|| name.to_owned().into())
    }

    pub fn languages() -> Vec<(&'static str, SharedString)> {
        LANGUAGES
            .iter()
            .map(|(code, texts)| {
                let name = find_text(texts, "language_name");
                (*code, name.unwrap_or(code).into())
            })
            .collect()
    }
}

fn supported(name: &str) -> Option<&'static str> {
    let name = name.to_lowercase();
    let mut parts = name.split(['-', '_']);
    let language = parts.next()?;
    let is_traditional = parts.any(|part| matches!(part, "hant" | "tw" | "hk" | "mo"));
    if language == "zh" && is_traditional {
        return None;
    }
    LANGUAGES.iter().map(|(code, _)| *code).find(|code| *code == language)
}

fn built_in(code: &str) -> BuiltIn {
    LANGUAGES
        .iter()
        .find(|(name, _)| *name == code)
        .map_or(&[], |(_, texts)| texts)
}

fn find_text(texts: BuiltIn, name: &str) -> Option<&'static str> {
    let slot = texts.binary_search_by(|(key, _)| (*key).cmp(name)).ok()?;
    Some(texts[slot].1)
}

fn add(texts: &mut Texts, section: &str, content: &str) {
    if let Ok(table) = content.parse() {
        insert(texts, section, table);
    }
}

fn insert(texts: &mut Texts, section: &str, table: toml::Table) {
    for (name, value) in table {
        let name = format!("{section}.{name}");
        match value {
            toml::Value::String(text) => {
                texts.insert(name, text.into());
            }
            toml::Value::Table(nested) => insert(texts, &name, nested),
            _ => {}
        }
    }
}

pub fn searchable(text: &str) -> String {
    text.chars()
        .map(|letter| {
            if matches!(letter, 'I' | 'İ' | 'ı') {
                'i'
            } else {
                letter
            }
        })
        .flat_map(char::to_lowercase)
        .collect()
}

#[cfg(test)]
mod tests;
