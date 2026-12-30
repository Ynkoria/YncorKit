use super::numbers::Numbers;
use crate::{Path, Point, at};

const CLOSE: f32 = 0.002;

pub(super) fn path(text: &str) -> Path {
    let mut reader = Reader { numbers: Numbers::new(text), path: Path::default(), pull: None };
    let mut known = None;
    loop {
        let letter = reader.numbers.letter();
        let Some(letter) = letter.or(known) else {
            break;
        };
        if reader.step(letter).is_none() {
            break;
        }
        known = match letter {
            'M' => Some('L'),
            'm' => Some('l'),
            'Z' | 'z' => None,
            _ => Some(letter),
        };
    }
    reader.path
}

#[derive(Clone, Copy, PartialEq)]
enum Pull {
    Quad(Point),
    Cubic(Point),
}

struct Reader<'a> {
    numbers: Numbers<'a>,
    path: Path,
    pull: Option<Pull>,
}

impl Reader<'_> {
    fn point(&mut self, near: bool) -> Option<Point> {
        let point = at(self.numbers.number()?, self.numbers.number()?);
        Some(if near { point + self.path.last() } else { point })
    }

    fn step(&mut self, letter: char) -> Option<()> {
        let near = letter.is_ascii_lowercase();
        let last = self.path.last();
        let pull = self.pull.take();
        match letter.to_ascii_uppercase() {
            'M' => {
                let to = self.point(near)?;
                self.path.move_to(to);
            }
            'L' => {
                let to = self.point(near)?;
                self.path.line_to(to);
            }
            'H' => {
                let x = self.numbers.number()?;
                self.path.line_to(at(if near { last.x + x } else { x }, last.y));
            }
            'V' => {
                let y = self.numbers.number()?;
                self.path.line_to(at(last.x, if near { last.y + y } else { y }));
            }
            'C' => {
                let first = self.point(near)?;
                self.cubic(first, near)?;
            }
            'S' => {
                let first = if let Some(Pull::Cubic(pull)) = pull { last * 2. - pull } else { last };
                self.cubic(first, near)?;
            }
            'Q' => {
                let over = self.point(near)?;
                self.quad(over, near)?;
            }
            'T' => {
                let over = if let Some(Pull::Quad(pull)) = pull { last * 2. - pull } else { last };
                self.quad(over, near)?;
            }
            'A' => {
                let radii = self.point(false)?;
                let tilt = self.numbers.number()?.to_radians();
                let flags = (self.numbers.flag()?, self.numbers.flag()?);
                let to = self.point(near)?;
                self.path.arc_to(radii, tilt, flags, to, CLOSE);
            }
            'Z' => self.path.close(),
            _ => return None,
        }
        Some(())
    }

    fn cubic(&mut self, first: Point, near: bool) -> Option<()> {
        let (second, to) = (self.point(near)?, self.point(near)?);
        self.path.cubic_to(first, second, to);
        self.pull = Some(Pull::Cubic(second));
        Some(())
    }

    fn quad(&mut self, over: Point, near: bool) -> Option<()> {
        let to = self.point(near)?;
        self.path.quad_to(over, to);
        self.pull = Some(Pull::Quad(over));
        Some(())
    }
}
