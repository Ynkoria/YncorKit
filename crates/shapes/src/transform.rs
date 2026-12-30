use crate::{Point, at};

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Transform {
    across: Point,
    down: Point,
    shift: Point,
}

impl Default for Transform {
    fn default() -> Self {
        Self::scale(1., 1.)
    }
}

impl Transform {
    pub const fn new(across: Point, down: Point, shift: Point) -> Self {
        Self { across, down, shift }
    }

    pub const fn translation(x: f32, y: f32) -> Self {
        Self::new(at(1., 0.), at(0., 1.), at(x, y))
    }

    pub const fn scale(x: f32, y: f32) -> Self {
        Self::new(at(x, 0.), at(0., y), at(0., 0.))
    }

    pub fn rotation(radians: f32) -> Self {
        let (sin, cos) = radians.sin_cos();
        Self::new(at(cos, sin), at(-sin, cos), at(0., 0.))
    }

    pub fn then(self, next: Self) -> Self {
        Self {
            across: next.turn(self.across),
            down: next.turn(self.down),
            shift: next.apply(self.shift),
        }
    }

    pub fn apply(self, point: Point) -> Point {
        self.turn(point) + self.shift
    }

    pub fn size(self) -> f32 {
        self.across.cross(self.down).abs().sqrt()
    }

    fn turn(self, point: Point) -> Point {
        self.across * point.x + self.down * point.y
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::f32::consts::FRAC_PI_2;

    #[test]
    fn steps_apply_in_order() {
        let all = Transform::translation(1., 0.).then(Transform::scale(2., 3.)).then(Transform::rotation(FRAC_PI_2));
        let place = all.apply(at(1., 1.));
        assert!((place - at(-3., 4.)).length() < 1e-5, "{place:?}");
        assert!((all.size() - 6_f32.sqrt()).abs() < 1e-5);
    }
}
