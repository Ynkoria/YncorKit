mod side;

use crate::{Cubic, Path, Point, Quad, Step};
use side::{Piece, Side};

const CLOSE: f32 = 0.05;
const WIDEST_TURN: f32 = 0.77;
const DEEPEST: u32 = 6;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Cap {
    #[default]
    Butt,
    Square,
    Round,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Join {
    #[default]
    Miter,
    Round,
    Bevel,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Pen {
    pub width: f32,
    pub cap: Cap,
    pub join: Join,
    pub miter_limit: f32,
}

pub fn outline(path: &Path, pen: &Pen) -> Path {
    let mut result = Path::default();
    if pen.width > 0. && pen.width.is_finite() {
        let mut line = Line::default();
        for step in path.steps() {
            match *step {
                Step::Move(to) => {
                    line.finish(false, pen, &mut result);
                    line = Line { start: to, last: to, ..Line::default() };
                }
                Step::Line(to) => line.straight(to),
                Step::Quad(over, to) => line.bent(Quad { from: line.last, over, to }, 0),
                Step::Cubic(first, second, to) => {
                    let cubic = Cubic { from: line.last, first, second, to };
                    cubic.quads(CLOSE, |quad| line.bent(quad, 0));
                }
                Step::Close => {
                    line.straight(line.start);
                    line.finish(true, pen, &mut result);
                    line = Line { start: line.start, last: line.start, ..Line::default() };
                }
            }
        }
        line.finish(false, pen, &mut result);
    }
    result
}

#[derive(Default)]
struct Line {
    start: Point,
    last: Point,
    pieces: Vec<Piece>,
    drawn: bool,
}

impl Line {
    fn straight(&mut self, to: Point) {
        self.drawn = true;
        if let Some(way) = (to - self.last).unit() {
            self.pieces.push(Piece { from: self.last, over: None, to, ways: [way; 2] });
            self.last = to;
        }
    }

    fn bent(&mut self, curve: Quad, depth: u32) {
        let ways = [curve.over - curve.from, curve.to - curve.over].map(Point::unit);
        let [Some(first), Some(second)] = ways else {
            return self.straight(curve.to);
        };
        if first.dot(second) >= WIDEST_TURN {
            self.drawn = true;
            self.pieces.push(Piece { from: curve.from, over: Some(curve.over), to: curve.to, ways: [first, second] });
            self.last = curve.to;
        } else if depth < DEEPEST {
            let (start, end) = curve.split(0.5);
            self.bent(start, depth + 1);
            self.bent(end, depth + 1);
        } else {
            self.straight(curve.over);
            self.straight(curve.to);
        }
    }

    fn finish(&mut self, closed: bool, pen: &Pen, result: &mut Path) {
        let half = pen.width / 2.;
        let (Some(first), Some(last)) = (self.pieces.first().copied(), self.pieces.last().copied()) else {
            if self.drawn && pen.cap != Cap::Butt {
                side::dot(self.start, half, pen.cap, result);
            }
            return;
        };
        let mut side = Side { pen, half, result };
        side.begin(&first);
        self.pieces.windows(2).for_each(|pair| {
            side.follow(&pair[0]);
            side.join(&pair[0], &pair[1]);
        });
        side.follow(&last);
        if closed {
            side.join(&last, &first);
            side.end();
            side.begin(&last.back());
        } else {
            side.cap(last.to, last.ways[1]);
        }
        let mut pieces = self.pieces.iter().rev().map(Piece::back).peekable();
        while let Some(piece) = pieces.next() {
            side.follow(&piece);
            if let Some(next) = pieces.peek() {
                side.join(&piece, next);
            }
        }
        if closed {
            side.join(&first.back(), &last.back());
        } else {
            side.cap(first.from, -first.ways[0]);
        }
        side.end();
    }
}

#[cfg(test)]
mod tests;
