use super::{ABSENT, AREAS, NO_PRIVATE};
use crate::codec::Encoder;
use crate::{Error, Problem, Text};
use std::collections::BTreeSet;
use std::thread;

const BLOCK_SIZE: usize = 8 * 1024;
type Blobs = Vec<Vec<u8>>;

pub fn write(problems: &[Problem]) -> Result<(Vec<String>, Blobs), Error> {
    let languages: BTreeSet<_> = problems.iter().flat_map(|problem| problem.texts.keys().cloned()).collect();
    let languages: Vec<_> = languages.into_iter().collect();
    let parts = thread::scope(|scope| {
        let jobs: Vec<_> = languages.iter().map(|language| scope.spawn(|| write_language(problems, language))).collect();
        let failed = || Err(Error::Problem("Writing the texts stopped.".to_owned()));
        jobs.into_iter().map(|job| job.join().unwrap_or_else(|_| failed())).collect::<Result<Vec<_>, _>>()
    })?;
    let mut next = 1 + parts.len() as u32;
    let mut list = Vec::new();
    let mut blobs = Vec::new();
    for part in parts {
        list.push(next.to_le_bytes().to_vec());
        next += part.len() as u32;
        blobs.extend(part);
    }
    Ok((languages, [list, blobs].concat()))
}

fn write_language(problems: &[Problem], language: &str) -> Result<Blobs, Error> {
    let texts: Vec<_> = problems.iter().map(|problem| problem.texts.get(language)).collect();
    let all: Vec<_> = texts.iter().flatten().flat_map(|text| areas(text)).flatten().collect();
    let encoder = Encoder::new(&all);
    let mut places = Vec::new();
    let mut blocks = vec![Vec::new()];
    for (problem, text) in problems.iter().zip(texts) {
        let Some(text) = text else {
            places.push(ABSENT);
            continue;
        };
        let record = write_text(&encoder, text).ok_or_else(|| {
            Error::Problem(format!("{}: the text is too long", problem.name))
        })?;
        if blocks.last().is_some_and(|block| block.len() >= BLOCK_SIZE) {
            blocks.push(Vec::new());
        }
        let number = blocks.len() - 1;
        if let Some(block) = blocks.last_mut() {
            places.push((number << 16 | block.len()) as u32);
            block.extend(record);
        }
    }
    let places = places.into_iter().flat_map(u32::to_le_bytes).collect();
    Ok([vec![encoder.table(), places], blocks].concat())
}

fn areas(text: &Text) -> [Option<&str>; AREAS] {
    [Some(&text.title), Some(&text.description), Some(&text.steps), text.private.as_deref()]
}

fn write_text(encoder: &Encoder, text: &Text) -> Option<Vec<u8>> {
    let mut lengths = Vec::new();
    let mut content = Vec::new();
    for area in areas(text) {
        let packed = area.map(|area| encoder.encode(area));
        let length = match &packed {
            Some(packed) => u16::try_from(packed.len()).ok().filter(|length| *length != NO_PRIVATE)?,
            None => NO_PRIVATE,
        };
        lengths.extend(length.to_le_bytes());
        content.extend(packed.unwrap_or_default());
    }
    Some([lengths, content].concat())
}
