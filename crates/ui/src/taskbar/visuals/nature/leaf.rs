use crate::taskbar::visuals::shape::Shape;
use crate::taskbar::visuals::{Paint, Pen};
use std::f32::consts::{FRAC_PI_2, TAU};

impl Shape {
    pub fn leaf(&mut self, [x, y]: [f32; 2], long: f32, angle: f32, wide: f32) -> &mut Self {
        let (sin, cos) = angle.sin_cos();
        let at = |along: f32, side: f32| {
            [x + (cos * along - sin * side) * long, y + (sin * along + cos * side) * long]
        };
        self.go(x, y).bend(at(0.62, wide), at(1., 0.)).bend(at(0.62, -wide), [x, y])
    }
}

impl Pen<'_> {
    pub fn sparkle(&mut self, [x, y]: [f32; 2], radius: f32, paint: impl Into<Paint>) {
        let points: [[f32; 2]; 8] = std::array::from_fn(|place| {
            let (sin, cos) = (place as f32 * TAU / 8. - FRAC_PI_2).sin_cos();
            let far = if place % 2 == 1 { radius * 0.2 } else { radius };
            [x + cos * far, y + sin * far]
        });
        self.shape(&points, paint);
    }
}
