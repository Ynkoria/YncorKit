use crate::Point;

const MOST_PARTS: f32 = 64.;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Quad {
    pub from: Point,
    pub over: Point,
    pub to: Point,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Cubic {
    pub from: Point,
    pub first: Point,
    pub second: Point,
    pub to: Point,
}

impl Quad {
    pub fn line(from: Point, to: Point) -> Self {
        Self { from, over: from.toward(to, 0.5), to }
    }

    pub fn place(&self, part: f32) -> Point {
        self.from.toward(self.over, part).toward(self.over.toward(self.to, part), part)
    }

    pub fn split(&self, part: f32) -> (Self, Self) {
        let first = self.from.toward(self.over, part);
        let second = self.over.toward(self.to, part);
        let middle = first.toward(second, part);
        (Self { from: self.from, over: first, to: middle }, Self { from: middle, over: second, to: self.to })
    }

    pub fn between(&self, start: f32, end: f32) -> Self {
        let rest = if start > 0. { self.split(start).1 } else { *self };
        if end >= 1. { rest } else { rest.split((end - start) / (1. - start)).0 }
    }

    pub fn monotone(&self, mut found: impl FnMut(Self)) {
        let turn = |from: f32, over: f32, to: f32| {
            let part = (from - over) / (from - over - over + to);
            if part > 0. && part < 1. { part } else { 1. }
        };
        let across = turn(self.from.x, self.over.x, self.to.x);
        let down = turn(self.from.y, self.over.y, self.to.y);
        let mut start = 0.;
        for end in [across.min(down), across.max(down), 1.] {
            if end > start {
                let mut piece = self.between(start, end);
                let ends = (piece.from, piece.to);
                piece.over.x = piece.over.x.clamp(ends.0.x.min(ends.1.x), ends.0.x.max(ends.1.x));
                piece.over.y = piece.over.y.clamp(ends.0.y.min(ends.1.y), ends.0.y.max(ends.1.y));
                found(piece);
                start = end;
            }
        }
    }

    pub fn flatten(&self, close: f32, mut found: impl FnMut(Point)) {
        let bend = (self.from - self.over * 2. + self.to).length();
        let parts = (bend / (4. * close)).sqrt().ceil().clamp(1., MOST_PARTS);
        for part in 1..parts as u32 {
            found(self.place(part as f32 / parts));
        }
        found(self.to);
    }
}

impl Cubic {
    pub fn quads(&self, close: f32, mut found: impl FnMut(Quad)) {
        let bend = self.to - self.second * 3. + self.first * 3. - self.from;
        let off = bend.length() * 3_f32.sqrt() / 36.;
        let parts = (off / close).cbrt().ceil().clamp(1., MOST_PARTS);
        let mut from = self.from;
        for part in 1..=parts as u32 {
            let (start, end) = ((part - 1) as f32 / parts, part as f32 / parts);
            let to = if end >= 1. { self.to } else { self.place(end) };
            let reach = (end - start) / 4.;
            let over = (from + to) * 0.5 + (self.speed(start) - self.speed(end)) * reach;
            found(Quad { from, over, to });
            from = to;
        }
    }

    fn place(&self, part: f32) -> Point {
        let rest = 1. - part;
        self.from * (rest * rest * rest)
            + self.first * (3. * rest * rest * part)
            + self.second * (3. * rest * part * part)
            + self.to * (part * part * part)
    }

    fn speed(&self, part: f32) -> Point {
        let rest = 1. - part;
        (self.first - self.from) * (3. * rest * rest)
            + (self.second - self.first) * (6. * rest * part)
            + (self.to - self.second) * (3. * part * part)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::at;

    #[test]
    fn a_curve_splits_where_it_turns() {
        let curve = Quad { from: at(0., 0.), over: at(5., 10.), to: at(10., 0.) };
        let mut pieces = Vec::new();
        curve.monotone(|piece| pieces.push(piece));
        assert_eq!(pieces.len(), 2);
        assert_eq!(pieces[0].to, at(5., 5.));
        let mut points = Vec::new();
        curve.flatten(0.01, |point| points.push(point));
        assert!(points.len() > 5 && points.last() == Some(&at(10., 0.)));
    }

    #[test]
    fn quads_stay_near_the_cubic() {
        let curve = Cubic { from: at(0., 0.), first: at(0., 80.), second: at(100., -80.), to: at(100., 0.) };
        let mut quads = Vec::new();
        curve.quads(0.1, |quad| quads.push(quad));
        let parts = quads.len() as f32;
        for (index, quad) in quads.iter().enumerate() {
            let near = curve.place((index as f32 + 0.25) / parts);
            assert!((quad.place(0.25) - near).length() < 0.12);
        }
    }
}
