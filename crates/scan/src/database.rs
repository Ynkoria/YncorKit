use crate::finding::Status;
use std::sync::OnceLock;
use yncorkit_database::Database;
pub use yncorkit_database::Text;

static CONTENT: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/problems.yncorkit"));

pub fn database() -> &'static Database {
    static DATABASE: OnceLock<Database> = OnceLock::new();
    DATABASE.get_or_init(|| Database::open(CONTENT).unwrap_or_default())
}

pub fn is_ready() -> bool {
    database().problem_count() > 0
}

pub fn problem_text(language: &str, problem: &str) -> Option<Text> {
    database().text(language, problem)
}

pub fn problem_names() -> impl Iterator<Item = &'static str> {
    database().names()
}

pub fn rule_names() -> impl Iterator<Item = (&'static str, Status)> {
    database().rules().map(|rule| (rule.name, rule.status.into()))
}
