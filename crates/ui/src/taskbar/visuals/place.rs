use gpui::*;

#[derive(Clone, Copy, Debug)]
pub struct Place {
    across: [f32; 2],
    down: [f32; 2],
    at: [f32; 2],
}

impl Place {
    pub fn new(corner: Point<Pixels>) -> Self {
        Self { across: [1., 0.], down: [0., 1.], at: [corner.x.into(), corner.y.into()] }
    }

    pub fn spot(&self, [x, y]: [f32; 2]) -> [f32; 2] {
        [0, 1].map(|side| self.at[side] + self.across[side] * x + self.down[side] * y)
    }

    pub fn point(&self, to: [f32; 2]) -> Point<Pixels> {
        let [x, y] = self.spot(to);
        point(px(x), px(y))
    }

    pub fn moved(&self, to: [f32; 2], turn: f32, [wide, tall]: [f32; 2]) -> Self {
        let (sin, cos) = turn.sin_cos();
        let turned = |x: f32, y: f32| [0, 1].map(|side| self.across[side] * x + self.down[side] * y);
        Self { across: turned(cos * wide, sin * wide), down: turned(-sin * tall, cos * tall), at: self.spot(to) }
    }

    pub fn is_straight(&self) -> bool {
        self.across[1].abs() < 1e-4 && self.down[0].abs() < 1e-4
    }

    pub fn growth(&self) -> f32 {
        (self.across[0] * self.down[1] - self.across[1] * self.down[0]).abs().sqrt()
    }

    pub fn area(&self, [x, y, width, height]: [f32; 4]) -> Bounds<Pixels> {
        let (first, last) = (self.spot([x, y]), self.spot([x + width.max(0.), y + height.max(0.)]));
        let low = [0, 1].map(|side| first[side].min(last[side]));
        let long = [0, 1].map(|side| (first[side] - last[side]).abs());
        bounds(point(px(low[0]), px(low[1])), size(px(long[0]), px(long[1])))
    }
}

#[cfg(test)]
mod tests {
    use super::Place;
    use gpui::{point, px};
    use std::f32::consts::FRAC_PI_2;

    #[test]
    fn places_are_kept_inside_each_other() {
        let start = Place::new(point(px(100.), px(50.)));
        assert_eq!(start.spot([3., 4.]), [103., 54.]);
        let flipped = start.moved([20., 0.], 0., [-1., 1.]);
        assert_eq!(flipped.spot([5., 1.]), [115., 51.]);
        assert!(flipped.is_straight());
        assert_eq!(flipped.area([0., 0., 5., 2.]), start.area([15., 0., 5., 2.]));
        let turned = start.moved([0., 0.], FRAC_PI_2, [2., 2.]);
        let [x, y] = turned.spot([1., 0.]);
        assert!((x - 100.).abs() < 0.001 && (y - 52.).abs() < 0.001);
        assert!(!turned.is_straight());
        assert!((turned.growth() - 2.).abs() < 0.001);
    }
}
