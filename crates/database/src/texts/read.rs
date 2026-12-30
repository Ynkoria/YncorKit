use super::{ABSENT, AREAS, NO_PRIVATE};
use crate::Text;
use crate::bytes::{number, part, short};
use crate::codec::Words;
use crate::container::Container;
use std::sync::OnceLock;

#[derive(Default)]
pub struct Texts {
    container: Container,
    languages: Vec<Language>,
}

struct Language {
    name: String,
    content: OnceLock<Option<Content>>,
}

struct Content {
    words: Words,
    places: Vec<u8>,
    first_block: u32,
}

impl Texts {
    pub fn new(container: Container, languages: Vec<String>) -> Self {
        let languages = languages.into_iter().map(|name| Language { name, content: OnceLock::new() });
        Self { container, languages: languages.collect() }
    }

    pub fn languages(&self) -> impl Iterator<Item = &str> {
        self.languages.iter().map(|language| language.name.as_str())
    }

    pub fn read(&self, language: &str, position: usize) -> Option<Text> {
        let content = self.content(language)?;
        let place = number(&content.places, position.checked_mul(4)?).filter(|place| *place != ABSENT)?;
        let block = self.container.blob(content.first_block.checked_add(place >> 16)?).ok()?;
        let start = place as usize & 0xffff;
        let mut offset = start + AREAS * 2;
        let mut next = |area: usize| {
            let length = short(&block, start + area * 2).filter(|length| *length != NO_PRIVATE)?;
            let packed = part(&block, offset, usize::from(length))?;
            offset += packed.len();
            content.words.decode(packed)
        };
        Some(Text { title: next(0)?, description: next(1)?, steps: next(2)?, private: next(3) })
    }

    fn content(&self, language: &str) -> Option<&Content> {
        let position = self.languages.iter().position(|known| known.name == language)?;
        let load = || {
            let first = self.container.blob(u32::try_from(position + 1).ok()?).ok()?;
            let first = number(&first, 0)?;
            Some(Content {
                words: Words::new(self.container.blob(first).ok()?)?,
                places: self.container.blob(first.checked_add(1)?).ok()?,
                first_block: first.checked_add(2)?,
            })
        };
        self.languages[position].content.get_or_init(load).as_ref()
    }
}
