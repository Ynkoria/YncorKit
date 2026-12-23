use super::Picture;
use super::shape::{Grid, Line, Shape, grid_len};

pub const UNKNOWN: char = '\u{fffd}';
const LETTERS: &str = "0123456789+-−×x*/÷:=%^(),.√!?abcdefghijkmnopqrstuvwyzABCDEFGHJKLMNPQRTUVWXYZ";
const WORST_MATCH: f32 = 0.2;
const CLEAR_WIN: f32 = 0.012;
const RAISED: f32 = 0.3;
const SHIFTS: [(f32, f32); 4] = [(0., 0.), (0.5, 0.), (0., 0.5), (0.5, 0.5)];

struct Drawing {
    letter: char,
    picture: Picture,
    shape: Shape,
    height: f32,
    lift: f32,
    scale: f32,
}

#[derive(Default)]
pub struct Alphabet {
    drawings: Vec<Drawing>,
}

struct Sample {
    letter: char,
    grid: Grid,
    ratio: f32,
    pieces: usize,
    height: f32,
    lift: f32,
}

pub struct Samples(Vec<Sample>);

pub struct Letter {
    pub value: char,
    pub is_raised: bool,
}

impl Alphabet {
    pub fn add(&mut self, draw: impl Fn(char) -> Picture) {
        let Some(zero) = Shape::whole(&draw('0')) else {
            return;
        };
        let drawings = LETTERS.chars().filter_map(|letter| {
            let picture = draw(letter);
            let shape = Shape::whole(&picture)?;
            Some(Drawing {
                letter: if letter == '−' { '-' } else { letter },
                height: shape.height() / zero.height(),
                lift: (zero.bottom as f32 - shape.bottom as f32) / zero.height(),
                scale: zero.height(),
                picture,
                shape,
            })
        });
        self.drawings.extend(drawings);
    }

    pub fn fit(&self, height: f32) -> Samples {
        let samples = self.drawings.iter().flat_map(|drawing| {
            SHIFTS.iter().filter_map(move |shift| drawing.sample(height, *shift))
        });
        Samples(samples.collect())
    }
}

impl Drawing {
    fn sample(&self, height: f32, shift: (f32, f32)) -> Option<Sample> {
        let small = self.picture.shrink(&self.shape, self.scale / height, shift);
        let shape = Shape::whole(&small)?;
        Some(Sample {
            letter: self.letter,
            grid: shape.grid(&small),
            ratio: (shape.width() / shape.height()).ln(),
            pieces: shape.pieces,
            height: self.height,
            lift: self.lift,
        })
    }
}

impl Sample {
    fn distance(&self, grid: &Grid, seen: &Seen) -> f32 {
        let off = self.grid.iter().zip(grid).map(|(one, other)| (one - other).abs());
        let is_power = seen.is_raised && self.letter.is_ascii_digit();
        let place = if is_power {
            0.
        } else {
            (seen.height - self.height).abs() + (seen.lift - self.lift).abs()
        };
        off.sum::<f32>() / grid_len()
            + place * 0.25
            + (seen.ratio - self.ratio).abs() * 0.12
            + seen.pieces.abs_diff(self.pieces) as f32 * 0.03
    }
}

struct Seen {
    ratio: f32,
    height: f32,
    lift: f32,
    pieces: usize,
    is_raised: bool,
}

impl Samples {
    pub fn recognize(&self, picture: &Picture, shape: &Shape, line: &Line) -> Letter {
        let grid = shape.grid(picture);
        let height = shape.height() / line.height;
        let lift = (line.bottom - shape.bottom as f32) / line.height;
        let seen = Seen {
            ratio: (shape.width() / shape.height()).ln(),
            height,
            lift,
            pieces: shape.pieces,
            is_raised: lift > RAISED && (0.4..0.85).contains(&height),
        };
        let mut best = (f32::MAX, UNKNOWN);
        let mut second = f32::MAX;
        let mut word = (f32::MAX, UNKNOWN);
        for sample in &self.0 {
            let distance = sample.distance(&grid, &seen);
            if sample.letter.is_alphabetic() && !is_times(sample.letter) {
                if distance < word.0 {
                    word = (distance, sample.letter);
                }
            } else if is_same_sign(sample.letter, best.1) {
                best.0 = best.0.min(distance);
            } else if distance < best.0 {
                second = best.0;
                best = (distance, sample.letter);
            } else {
                second = second.min(distance);
            }
        }
        let (distance, value) = if word.0 + CLEAR_WIN < best.0 { word } else { best };
        let is_close = value == best.1 && second - distance < CLEAR_WIN;
        if distance > WORST_MATCH || is_close {
            return Letter { value: UNKNOWN, is_raised: false };
        }
        Letter { value, is_raised: seen.is_raised && value.is_ascii_digit() }
    }
}

fn is_same_sign(one: char, other: char) -> bool {
    one == other || is_times(one) && is_times(other)
}

fn is_times(letter: char) -> bool {
    matches!(letter, 'x' | 'X' | '×')
}
