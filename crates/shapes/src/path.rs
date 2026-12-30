use crate::{Arc, Cubic, Point, Quad, Transform};

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Step {
    Move(Point),
    Line(Point),
    Quad(Point, Point),
    Cubic(Point, Point, Point),
    Close,
}

#[derive(Clone, Debug, Default)]
pub struct Path {
    steps: Vec<Step>,
    start: Point,
    last: Point,
    open: bool,
}

impl Path {
    pub fn steps(&self) -> &[Step] {
        &self.steps
    }

    pub fn last(&self) -> Point {
        self.last
    }

    pub fn move_to(&mut self, to: Point) {
        self.start = to;
        self.last = to;
        self.open = true;
        self.steps.push(Step::Move(to));
    }

    pub fn line_to(&mut self, to: Point) {
        self.begin(to);
        self.last = to;
        self.steps.push(Step::Line(to));
    }

    pub fn quad_to(&mut self, over: Point, to: Point) {
        self.begin(over);
        self.last = to;
        self.steps.push(Step::Quad(over, to));
    }

    pub fn cubic_to(&mut self, first: Point, second: Point, to: Point) {
        self.begin(first);
        self.last = to;
        self.steps.push(Step::Cubic(first, second, to));
    }

    pub fn arc_to(&mut self, radii: Point, tilt: f32, (large, clockwise): (bool, bool), to: Point, close: f32) {
        self.begin(to);
        Arc { from: self.last, radii, tilt, large, clockwise, to }
            .quads(close, |Quad { over, to, .. }| self.steps.push(Step::Quad(over, to)));
        self.last = to;
    }

    pub fn close(&mut self) {
        if self.open {
            self.steps.push(Step::Close);
            self.last = self.start;
            self.open = false;
        }
    }

    pub fn transformed(mut self, by: Transform) -> Self {
        for step in &mut self.steps {
            *step = match *step {
                Step::Move(to) => Step::Move(by.apply(to)),
                Step::Line(to) => Step::Line(by.apply(to)),
                Step::Quad(over, to) => Step::Quad(by.apply(over), by.apply(to)),
                Step::Cubic(first, second, to) => Step::Cubic(by.apply(first), by.apply(second), by.apply(to)),
                Step::Close => Step::Close,
            };
        }
        self.start = by.apply(self.start);
        self.last = by.apply(self.last);
        self
    }

    pub fn lines(&self, close: f32, mut found: impl FnMut(Point, Point)) {
        let (mut start, mut last) = (Point::default(), Point::default());
        for step in &self.steps {
            let from = last;
            let mut line = |to: Point| {
                found(last, to);
                last = to;
            };
            match *step {
                Step::Move(to) => {
                    line(start);
                    (start, last) = (to, to);
                }
                Step::Line(to) => line(to),
                Step::Quad(over, to) => Quad { from, over, to }.flatten(close, line),
                Step::Cubic(first, second, to) => {
                    Cubic { from, first, second, to }.quads(close, |quad| quad.flatten(close, &mut line));
                }
                Step::Close => line(start),
            }
        }
        found(last, start);
    }

    fn begin(&mut self, first: Point) {
        if !self.open {
            let place = if self.steps.is_empty() { first } else { self.start };
            self.move_to(place);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::at;

    #[test]
    fn a_closed_shape_goes_on_from_its_start() {
        let mut path = Path::default();
        path.move_to(at(1., 1.));
        path.line_to(at(4., 1.));
        path.close();
        path.close();
        path.line_to(at(2., 2.));
        let steps = [
            Step::Move(at(1., 1.)),
            Step::Line(at(4., 1.)),
            Step::Close,
            Step::Move(at(1., 1.)),
            Step::Line(at(2., 2.)),
        ];
        assert_eq!(path.steps(), steps);
        let moved = path.transformed(Transform::translation(1., 0.));
        assert_eq!(moved.steps()[1], Step::Line(at(5., 1.)));
        assert_eq!(moved.last(), at(3., 2.));
    }
}
