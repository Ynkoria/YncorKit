mod alphabet;
mod picture;
mod shape;
mod sums;

pub use alphabet::Alphabet;
pub use picture::Picture;
pub use sums::{Solved, find_number, solve};

use alphabet::{Letter, Samples, UNKNOWN};
use shape::{Line, Shape};

const MAX_LINES: usize = 20;
const SMALLEST: f32 = 6.;
const JOINED: f32 = 0.75;
const SPACE: f32 = 0.46;
const WIDE_SPACE: f32 = 2.;

pub fn read_lines(picture: &Picture, alphabet: &Alphabet) -> Vec<String> {
    let mut fitted: Option<(f32, Samples)> = None;
    let mut texts = Vec::new();
    for line in Line::arrange(Shape::find(picture)).iter().take(MAX_LINES) {
        if line.height < SMALLEST {
            continue;
        }
        let samples = match fitted.take() {
            Some((height, samples)) if height == line.height => samples,
            _ => alphabet.fit(line.height),
        };
        texts.extend(read_line(picture, line, &samples));
        fitted = Some((line.height, samples));
    }
    texts
}

fn read_line(picture: &Picture, line: &Line, samples: &Samples) -> Vec<String> {
    let mut parts = vec![String::new()];
    let mut was_raised = false;
    let mut end = None;
    for shape in &line.shapes {
        let gap = end.map_or(0., |end: usize| shape.left as f32 - end as f32) / line.height;
        if gap > WIDE_SPACE {
            parts.push(String::new());
        }
        let Some(text) = parts.last_mut() else {
            continue;
        };
        if gap > SPACE && !text.is_empty() {
            text.push(' ');
        }
        for letter in read_shape(picture, shape, line, samples) {
            if letter.is_raised && !was_raised && !text.ends_with('^') {
                text.push('^');
            }
            text.push(letter.value);
            was_raised = letter.is_raised;
        }
        end = Some(shape.right);
    }
    parts
}

fn read_shape(picture: &Picture, shape: &Shape, line: &Line, samples: &Samples) -> Vec<Letter> {
    let letter = samples.recognize(picture, shape, line);
    if letter.value != UNKNOWN || shape.width() < line.height * JOINED {
        return vec![letter];
    }
    for (left, right) in shape.split(picture) {
        let first = samples.recognize(picture, &left, line);
        if first.value == UNKNOWN {
            continue;
        }
        let rest = read_shape(picture, &right, line, samples);
        if rest.iter().all(|letter| letter.value != UNKNOWN) {
            return std::iter::once(first).chain(rest).collect();
        }
    }
    vec![letter]
}
