use gpui::{Bounds, Pixels, point, px};

#[derive(Clone, Copy, Debug)]
pub struct Reach {
    low: [f32; 2],
    high: [f32; 2],
}

impl Default for Reach {
    fn default() -> Self {
        Self { low: [f32::MAX; 2], high: [f32::MIN; 2] }
    }
}

impl Reach {
    pub fn add(&mut self, spot: [f32; 2]) {
        for side in 0..2 {
            self.low[side] = self.low[side].min(spot[side]);
            self.high[side] = self.high[side].max(spot[side]);
        }
    }

    pub fn add_bend(&mut self, [from, over, to]: [[f32; 2]; 3]) {
        self.add(to);
        for side in 0..2 {
            let part = (from[side] - over[side]) / (from[side] - 2. * over[side] + to[side]);
            if part > 0. && part < 1. {
                let rest = 1. - part;
                self.widen(side, rest * rest * from[side] + 2. * rest * part * over[side] + part * part * to[side]);
            }
        }
    }

    pub fn add_curve(&mut self, [from, first, second, to]: [[f32; 2]; 4]) {
        self.add(to);
        for side in 0..2 {
            let [a, b, c, d] = [from, first, second, to].map(|spot| spot[side]);
            let (square, line, rest) = (d - 3. * c + 3. * b - a, 2. * (c - 2. * b + a), b - a);
            let root = (line * line - 4. * square * rest).max(0.).sqrt();
            let turns = if square.abs() < 1e-4 {
                [-rest / line; 2]
            } else {
                [(root - line) / (2. * square), (-root - line) / (2. * square)]
            };
            for part in turns.into_iter().filter(|part| *part > 0. && *part < 1.) {
                let rest = 1. - part;
                let near = rest * rest * (rest * a + 3. * part * b);
                self.widen(side, near + part * part * (3. * rest * c + part * d));
            }
        }
    }

    fn widen(&mut self, side: usize, value: f32) {
        self.low[side] = self.low[side].min(value);
        self.high[side] = self.high[side].max(value);
    }

    pub fn area(&self, around: f32) -> Bounds<Pixels> {
        let [low, high] = [self.low.map(|side| px(side - around)), self.high.map(|side| px(side + around))];
        Bounds::from_corners(point(low[0], low[1]), point(high[0], high[1]))
    }
}

#[cfg(test)]
mod tests {
    use super::Reach;
    use gpui::px;

    #[test]
    fn only_the_drawn_part_of_a_curve_counts() {
        let mut reach = Reach::default();
        reach.add([0., 0.]);
        reach.add_bend([[0., 0.], [5., 10.], [10., 0.]]);
        let area = reach.area(0.);
        assert_eq!((area.size.width, area.size.height), (px(10.), px(5.)));
        let mut reach = Reach::default();
        reach.add([0., 0.]);
        reach.add_curve([[0., 0.], [0., 10.], [10., 10.], [10., 0.]]);
        let area = reach.area(1.);
        assert_eq!((area.size.width, area.size.height), (px(12.), px(9.5)));
    }
}
