use super::place::Place;
use super::reach::Reach;
use gpui::{PathBuilder, px};
use std::f32::consts::{FRAC_PI_2, TAU};

const ROUND: f32 = 0.552_284_8;

#[derive(Clone, Copy, Debug)]
enum Step {
    Go([f32; 2]),
    Line([f32; 2]),
    Bend([f32; 2], [f32; 2]),
    Curve([f32; 2], [f32; 2], [f32; 2]),
    Close,
}

#[derive(Clone, Debug, Default)]
pub struct Shape(Vec<Step>);

impl Shape {
    pub fn of(points: &[[f32; 2]]) -> Self {
        let mut shape = Self::default();
        shape.points(points).close();
        shape
    }

    pub fn line_of(points: &[[f32; 2]]) -> Self {
        let mut shape = Self::default();
        shape.points(points);
        shape
    }

    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    pub fn go(&mut self, x: f32, y: f32) -> &mut Self {
        self.0.push(Step::Go([x, y]));
        self
    }

    pub fn line(&mut self, x: f32, y: f32) -> &mut Self {
        let step = if self.is_empty() { Step::Go([x, y]) } else { Step::Line([x, y]) };
        self.0.push(step);
        self
    }

    pub fn bend(&mut self, over: [f32; 2], to: [f32; 2]) -> &mut Self {
        self.0.push(Step::Bend(over, to));
        self
    }

    pub fn curve(&mut self, first: [f32; 2], second: [f32; 2], to: [f32; 2]) -> &mut Self {
        self.0.push(Step::Curve(first, second, to));
        self
    }

    pub fn close(&mut self) -> &mut Self {
        self.0.push(Step::Close);
        self
    }

    pub fn points(&mut self, points: &[[f32; 2]]) -> &mut Self {
        for (place, [x, y]) in points.iter().enumerate() {
            if place == 0 { self.go(*x, *y) } else { self.line(*x, *y) };
        }
        self
    }

    pub fn smooth(&mut self, points: &[[f32; 2]]) -> &mut Self {
        let (Some(first), Some(last)) = (points.first(), points.last()) else {
            return self;
        };
        self.line(first[0], first[1]);
        for pair in points.windows(2).skip(1) {
            let [[x, y], [next_x, next_y]] = [pair[0], pair[1]];
            self.bend([x, y], [x.midpoint(next_x), y.midpoint(next_y)]);
        }
        self.line(last[0], last[1])
    }

    pub fn round(&mut self, [x, y, width, height]: [f32; 4], corner: f32) -> &mut Self {
        let corner = corner.min(width / 2.).min(height / 2.).max(0.);
        let (right, bottom) = (x + width, y + height);
        self.go(x + corner, y).line(right - corner, y).bend([right, y], [right, y + corner]);
        self.line(right, bottom - corner).bend([right, bottom], [right - corner, bottom]);
        self.line(x + corner, bottom).bend([x, bottom], [x, bottom - corner]);
        self.line(x, y + corner).bend([x, y], [x + corner, y]).close()
    }

    pub fn dot(&mut self, x: f32, y: f32, radius: f32) -> &mut Self {
        self.oval([x, y], [radius, radius], 0.)
    }

    pub fn oval(&mut self, middle: [f32; 2], radii: [f32; 2], turn: f32) -> &mut Self {
        let start = around(middle, radii, turn, 0.);
        self.go(start[0], start[1]).arc(middle, radii, turn, [0., TAU]).close()
    }

    pub fn arc(&mut self, middle: [f32; 2], radii: [f32; 2], turn: f32, [from, to]: [f32; 2]) -> &mut Self {
        let start = around(middle, radii, turn, from);
        self.line(start[0], start[1]);
        let turns = ((to - from).abs() / FRAC_PI_2).ceil().max(1.);
        let step = (to - from) / turns;
        let reach = ROUND * step / FRAC_PI_2;
        let slope = |angle: f32| {
            let [x, y] = around([0., 0.], radii, turn, angle + FRAC_PI_2);
            [x * reach, y * reach]
        };
        for part in 0..turns as usize {
            let (first, last) = (from + step * part as f32, from + step * (part + 1) as f32);
            let [start, end] = [first, last].map(|angle| around(middle, radii, turn, angle));
            let [leave, arrive] = [first, last].map(slope);
            let over = [start[0] + leave[0], start[1] + leave[1]];
            self.curve(over, [end[0] - arrive[0], end[1] - arrive[1]], end);
        }
        self
    }

    pub(super) fn follow(&self, path: &mut PathBuilder, place: &Place) -> Reach {
        let (mut reach, mut last) = (Reach::default(), [0.; 2]);
        let point = |[x, y]: [f32; 2]| gpui::point(px(x), px(y));
        for step in &self.0 {
            match step.on(place) {
                Step::Go(to) => {
                    path.move_to(point(to));
                    reach.add(to);
                    last = to;
                }
                Step::Line(to) => {
                    path.line_to(point(to));
                    reach.add(to);
                    last = to;
                }
                Step::Bend(over, to) => {
                    path.curve_to(point(to), point(over));
                    reach.add_bend([last, over, to]);
                    last = to;
                }
                Step::Curve(first, second, to) => {
                    path.cubic_bezier_to(point(to), point(first), point(second));
                    reach.add_curve([last, first, second, to]);
                    last = to;
                }
                Step::Close => path.close(),
            }
        }
        reach
    }
}

impl Step {
    fn on(self, place: &Place) -> Self {
        match self {
            Self::Go(to) => Self::Go(place.spot(to)),
            Self::Line(to) => Self::Line(place.spot(to)),
            Self::Bend(over, to) => Self::Bend(place.spot(over), place.spot(to)),
            Self::Curve(first, second, to) => {
                Self::Curve(place.spot(first), place.spot(second), place.spot(to))
            }
            Self::Close => Self::Close,
        }
    }
}

fn around([x, y]: [f32; 2], [wide, tall]: [f32; 2], turn: f32, angle: f32) -> [f32; 2] {
    let ((sin, cos), (up, along)) = (turn.sin_cos(), angle.sin_cos());
    let (along, up) = (along * wide, up * tall);
    [x + along * cos - up * sin, y + along * sin + up * cos]
}
