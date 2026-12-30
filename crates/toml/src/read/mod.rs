mod letters;
mod numbers;
mod tree;
mod values;

use crate::{Error, Table};
use letters::Letters;
use tree::{Kind, Node};

const DEEPEST: usize = 80;

pub(crate) fn table(text: &str) -> Result<Table, Error> {
    let mut letters = Letters::new(text.strip_prefix('\u{feff}').unwrap_or(text));
    lines(&mut letters).map_err(|error| error.on_line(letters.line()))
}

fn lines(letters: &mut Letters) -> Result<Table, Error> {
    let mut root = Node::table(Kind::Named);
    let mut path: Vec<String> = Vec::new();
    loop {
        letters.skip_lines()?;
        if letters.is_done() {
            return root.finished();
        }
        if letters.take("[[") {
            path = letters.path()?;
            letters.skip_blank();
            letters.need("]]")?;
            root.add_to_list(&path)?;
        } else if letters.take("[") {
            path = letters.path()?;
            letters.skip_blank();
            letters.need("]")?;
            root.name_table(&path)?;
        } else {
            let (names, value) = letters.pair(0)?;
            root.open(&path)?.insert(&names, value)?;
        }
        letters.end_line()?;
    }
}
