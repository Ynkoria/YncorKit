use super::{FALLBACK, Translation};
use gpui::SharedString;
use std::cell::RefCell;
use std::collections::HashMap;
use yncorkit_scan::problem_text;

pub type ProblemTexts = RefCell<HashMap<String, ProblemText>>;

#[derive(Clone, Debug, Default)]
pub struct ProblemText {
    pub title: SharedString,
    pub description: SharedString,
    pub steps: SharedString,
    pub private: SharedString,
}

impl Translation {
    pub fn problem(&self, name: &str) -> ProblemText {
        let mut known = self.problems.borrow_mut();
        if let Some(text) = known.get(name) {
            return text.clone();
        }
        let text = problem_text(self.selected, name).or_else(|| problem_text(FALLBACK, name));
        let text = text.map_or_else(ProblemText::default, |text| ProblemText {
            title: text.title.into(),
            description: text.description.into(),
            steps: text.steps.into(),
            private: text.private.unwrap_or_default().into(),
        });
        known.insert(name.to_owned(), text.clone());
        text
    }
}
