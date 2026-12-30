use crate::taskbar::visuals::shape::Shape;
use crate::taskbar::visuals::{Ink, Pen};
use std::f32::consts::{FRAC_PI_2, PI};

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Rim {
    pub width: f32,
    pub height: f32,
    pub thick: f32,
    pub long: f32,
    across: f32,
    bend: f32,
    cuts: [f32; 9],
}

impl Rim {
    pub fn new(width: f32, height: f32, thick: f32) -> Self {
        let (across, down) = ((width - 2. * thick).max(1.), (height - 2. * thick).max(1.));
        let bend = PI * thick / 4.;
        let mut cuts = [0.; 9];
        for (place, long) in [across, bend, down, bend, across, bend, down, bend].into_iter().enumerate() {
            cuts[place + 1] = cuts[place] + long;
        }
        Self { width, height, thick, long: cuts[8], across, bend, cuts }
    }

    pub fn across(&self) -> f32 {
        self.across
    }

    pub fn at(&self, along: f32, deep: f32) -> ([f32; 2], f32) {
        let (thick, cuts) = (self.thick, &self.cuts);
        let along = along.rem_euclid(self.long);
        let (right, bottom, radius) = (self.width - thick, self.height - thick, thick - deep);
        let turned = |from: f32| ((along - from) / self.bend * FRAC_PI_2).sin_cos();
        let angle = |from: f32| (along - from) / self.bend * FRAC_PI_2;
        if along < cuts[1] {
            ([thick + along, deep], 0.)
        } else if along < cuts[2] {
            let (sin, cos) = turned(cuts[1]);
            ([right + radius * sin, thick - radius * cos], angle(cuts[1]))
        } else if along < cuts[3] {
            ([self.width - deep, thick + along - cuts[2]], FRAC_PI_2)
        } else if along < cuts[4] {
            let (sin, cos) = turned(cuts[3]);
            ([right + radius * cos, bottom + radius * sin], FRAC_PI_2 + angle(cuts[3]))
        } else if along < cuts[5] {
            ([right - (along - cuts[4]), self.height - deep], PI)
        } else if along < cuts[6] {
            let (sin, cos) = turned(cuts[5]);
            ([thick - radius * sin, bottom + radius * cos], PI + angle(cuts[5]))
        } else if along < cuts[7] {
            ([deep, bottom - (along - cuts[6])], PI * 1.5)
        } else {
            let (sin, cos) = turned(cuts[7]);
            ([thick - radius * cos, thick - radius * sin], PI * 1.5 + angle(cuts[7]))
        }
    }

    pub fn spot(&self, along: f32, deep: f32) -> [f32; 2] {
        self.at(along, deep).0
    }

    pub fn is_corner(&self, along: f32) -> bool {
        let along = along.rem_euclid(self.long);
        (1..9).step_by(2).any(|cut| along >= self.cuts[cut] && along < self.cuts.get(cut + 1).copied().unwrap_or(self.long))
    }

    pub fn corners(&self) -> [f32; 4] {
        [1, 3, 5, 7].map(|cut| self.cuts[cut] + self.bend / 2.)
    }

    pub fn steps(&self, from: f32, to: f32, step: f32) -> Vec<f32> {
        let fine = (self.bend / 7.).min(step).max(0.5);
        let (first, last) = ((from / self.long).floor() as i32, (to / self.long).floor() as i32);
        let laps = (first..=last).flat_map(|lap| self.cuts[1..].iter().map(move |cut| cut + lap as f32 * self.long));
        let cuts: Vec<f32> = laps.chain([to]).collect();
        let (mut along, mut next, mut found) = (from, 0, vec![from]);
        while along < to - 0.01 {
            while cuts[next] <= along + 0.01 && next + 1 < cuts.len() {
                next += 1;
            }
            let step = if self.is_corner(along + 0.02) { fine } else { step };
            along = (along + step).min(cuts[next].max(along + 0.02)).min(to);
            found.push(along);
        }
        found
    }

    pub fn from_below(&self, part: f32, side: f32) -> f32 {
        self.long / 2. + self.across / 2. + side * part * self.long / 2.
    }

    pub fn height_of(&self, along: f32) -> f32 {
        let part = ((along - self.across / 2. - self.long / 2.) / self.long).rem_euclid(1.);
        if part < 0.5 { part * 2. } else { 2. - part * 2. }
    }

    pub fn shade_of(&self, along: f32) -> f32 {
        1. - (2. * (along / self.long).rem_euclid(1.) - 1.).abs()
    }

    pub fn line(&self, steps: &[f32], deep: impl Fn(f32) -> f32) -> Shape {
        let points: Vec<_> = steps.iter().map(|along| self.spot(*along, deep(*along))).collect();
        Shape::line_of(&points)
    }

    pub fn ribbon(&self, steps: &[f32], outer: impl Fn(usize) -> f32, inner: impl Fn(usize) -> f32) -> Shape {
        let there = steps.iter().enumerate().map(|(place, along)| self.spot(*along, outer(place)));
        let back = steps.iter().enumerate().rev().map(|(place, along)| self.spot(*along, inner(place)));
        Shape::of(&there.chain(back).collect::<Vec<_>>())
    }

    pub fn rail(&self, deep: f32) -> Shape {
        let mut shape = Shape::default();
        let inside = [self.thick * deep, self.thick * deep, self.width - 2. * self.thick * deep, self.height - 2. * self.thick * deep];
        shape.round(inside, self.thick * (1. - deep));
        shape
    }

    pub fn each_corner(&self) -> [([f32; 2], [f32; 2]); 4] {
        let (width, height) = (self.width, self.height);
        [([0., 0.], [1., 1.]), ([width, 0.], [-1., 1.]), ([width, height], [-1., -1.]), ([0., height], [1., -1.])]
    }
}

const FARTHEST: f32 = 3.;

impl Pen<'_> {
    pub fn put(&mut self, rim: &Rim, along: f32, deep: f32, draw: impl FnOnce(&mut Pen)) {
        let (to, turn) = rim.at(along, deep);
        if self.sees(to, rim.thick * FARTHEST) {
            self.moved(to, turn, [1., 1.], draw);
        }
    }

    pub fn stick(&mut self, from: [f32; 2], to: [f32; 2], width: f32, ink: Ink) {
        self.trace_round(&Shape::line_of(&[from, to]), width, ink);
    }

    pub fn spot(&mut self, at: [f32; 2], radius: f32, ink: Ink) {
        self.dot(at[0], at[1], radius, ink);
    }
}

#[cfg(test)]
mod tests {
    use super::Rim;

    #[test]
    fn the_way_around_is_closed_and_even() {
        let rim = Rim::new(1920., 1080., 36.);
        let steps = rim.steps(0., rim.long, 20.);
        assert!(steps.len() < 400 && steps.windows(2).all(|pair| pair[1] > pair[0]));
        for pair in steps.windows(2) {
            let ([x, y], [next_x, next_y]) = (rim.spot(pair[0], 18.), rim.spot(pair[1], 18.));
            assert!((next_x - x).hypot(next_y - y) < 21., "{pair:?}");
        }
        let (first, last) = (rim.spot(0., 0.), rim.spot(rim.long - 0.001, 0.));
        assert!((first[0] - last[0]).abs() < 0.1 && (first[1] - last[1]).abs() < 0.1);
        assert!(rim.height_of(rim.from_below(0.3, 1.)) - 0.3 < 0.001);
        assert!(rim.height_of(rim.from_below(1., -1.)) > 0.999);
    }

    #[test]
    fn nothing_leaves_the_edge() {
        let rim = Rim::new(800., 450., 38.);
        for along in rim.steps(-300., rim.long + 300., 9.) {
            let [x, y] = rim.spot(along, 38.);
            let deep = x.min(y).min(800. - x).min(450. - y);
            assert!((deep - 38.).abs() < 0.1, "{along}: {deep}");
        }
    }
}
