mod bytes;
mod cipher;
mod codec;
mod container;
mod error;
mod index;
mod problem;
mod texts;
#[cfg(test)]
mod tests;

pub use container::attach_signature;
pub use error::Error;
pub use index::{DataFilter, Numbers, ResolvedBy, Rule, Strings};
pub use problem::{Problem, ProblemRule, Status, Text};

use container::Container;
use index::Index;
use texts::Texts;

pub const EXTENSION: &str = "yncorkit";

#[derive(Default)]
pub struct Database {
    index: Index,
    texts: Texts,
}

impl Database {
    pub fn open(data: &'static [u8]) -> Result<Self, Error> {
        Self::load(Container::open(data)?)
    }

    pub fn open_signed(data: Vec<u8>, keys: &[&str]) -> Result<Self, Error> {
        Self::load(Container::open_signed(data, keys)?)
    }

    fn load(container: Container) -> Result<Self, Error> {
        let index = Index::new(container.blob(0)?)?;
        let texts = Texts::new(container, index.languages());
        Ok(Self { index, texts })
    }

    pub fn problem_count(&self) -> usize {
        self.index.problem_count()
    }

    pub fn names(&self) -> impl Iterator<Item = &str> {
        (0..self.index.problem_count()).map(|position| self.index.name(position))
    }

    pub fn rules(&self) -> impl Iterator<Item = Rule<'_>> {
        (0..self.index.problem_count()).filter_map(|position| self.index.rule(position))
    }

    pub fn candidates(&self, channel: &str, source: &str, event_id: u32) -> impl Iterator<Item = Rule<'_>> {
        self.index.candidates(channel, source, event_id)
    }

    pub fn languages(&self) -> impl Iterator<Item = &str> {
        self.texts.languages()
    }

    pub fn text(&self, language: &str, problem: &str) -> Option<Text> {
        self.texts.read(language, self.index.position(problem)?)
    }
}

pub fn build(mut problems: Vec<Problem>) -> Result<Vec<u8>, Error> {
    problems.sort_by(|first, second| {
        fn order(problem: &Problem) -> (bool, Option<u8>, &str) {
            (problem.is_general(), problem.rule.as_ref().map(|rule| rule.priority), &problem.name)
        }
        order(first).cmp(&order(second))
    });
    let (languages, texts) = texts::write(&problems)?;
    let index = index::write(&problems, &languages)?;
    container::write([vec![index], texts].concat())
}
