use crate::style::corner_scale;
use gpui::*;
use std::f32::consts::{FRAC_PI_2, PI, TAU};

const INNER: f32 = 0.405;
const CENTER: f32 = 0.325;
const LABEL: f32 = 0.718;
const GAP: f32 = 0.034;
const CORNER: f32 = 0.075;

#[derive(Clone, Copy, Debug)]
pub struct Shape {
    pub count: usize,
    pub radius: f32,
}

impl Shape {
    pub fn center_radius(self) -> f32 {
        self.radius * CENTER
    }

    pub fn is_center(self, x: f32, y: f32) -> bool {
        x.hypot(y) <= self.center_radius()
    }

    pub fn is_inside(self, x: f32, y: f32) -> bool {
        x.hypot(y) <= self.radius
    }

    pub fn slice_at(self, x: f32, y: f32) -> Option<usize> {
        if x.hypot(y) < self.radius * INNER {
            return None;
        }
        let turn = (y.atan2(x) + FRAC_PI_2).rem_euclid(TAU) / TAU;
        Some((turn * self.count as f32).round() as usize % self.count)
    }

    pub fn label_position(self, slice: usize) -> (f32, f32) {
        let angle = self.direction(slice);
        let distance = self.radius * LABEL;
        (distance * angle.cos(), distance * angle.sin())
    }

    pub fn edge_position(self, slice: usize) -> (f32, f32) {
        let angle = self.direction(slice);
        (self.radius * angle.cos(), self.radius * angle.sin())
    }

    fn direction(self, slice: usize) -> f32 {
        slice as f32 * TAU / self.count as f32 - FRAC_PI_2
    }

    pub fn slice_path(
        self,
        slice: usize,
        center: Point<Pixels>,
        mut path: PathBuilder,
    ) -> Option<Path> {
        let (outer, inner) = (self.radius, self.radius * INNER);
        let (gap, corner) = (self.radius * GAP, self.radius * CORNER * corner_scale().min(2.2));
        let half = PI / self.count as f32;
        let at = |radius: f32, angle: f32| {
            center + point(px(radius * angle.cos()), px(radius * angle.sin()))
        };
        let round = |radius| point(px(radius), px(radius));
        let toward = |from: Point<Pixels>, to: Point<Pixels>| {
            let way = to - from;
            from + way * (corner / (outer - inner))
        };
        let direction = self.direction(slice);
        let outer_half = half - (gap / outer).asin();
        let inner_half = half - (gap / inner).asin();
        let (outer_cut, inner_cut) = (corner / outer, corner / inner);
        let outer_ends = [-1., 1.].map(|side| at(outer, direction + side * outer_half));
        let inner_ends = [-1., 1.].map(|side| at(inner, direction + side * inner_half));
        let first = at(outer, direction - outer_half + outer_cut);
        path.move_to(first);
        path.arc_to(
            round(outer),
            px(0.),
            false,
            true,
            at(outer, direction + outer_half - outer_cut),
        );
        path.curve_to(toward(outer_ends[1], inner_ends[1]), outer_ends[1]);
        path.line_to(toward(inner_ends[1], outer_ends[1]));
        path.curve_to(at(inner, direction + inner_half - inner_cut), inner_ends[1]);
        path.arc_to(
            round(inner),
            px(0.),
            false,
            false,
            at(inner, direction - inner_half + inner_cut),
        );
        path.curve_to(toward(inner_ends[0], outer_ends[0]), inner_ends[0]);
        path.line_to(toward(outer_ends[0], inner_ends[0]));
        path.curve_to(first, outer_ends[0]);
        path.close();
        path.build().ok()
    }
}

#[cfg(test)]
mod tests {
    use gpui::{PathBuilder, point, px};
    use super::Shape;

    #[test]
    fn slices_are_found_by_direction() {
        let shape = Shape {
            count: 6,
            radius: 100.,
        };
        assert_eq!(shape.slice_at(0., -80.), Some(0));
        assert_eq!(shape.slice_at(70., -40.), Some(1));
        assert_eq!(shape.slice_at(0., 80.), Some(3));
        assert_eq!(shape.slice_at(-70., -40.), Some(5));
        assert_eq!(shape.slice_at(-10., -80.), Some(0));
        assert_eq!(shape.slice_at(5., 5.), None);
    }

    #[test]
    fn every_label_lies_in_its_own_slice() {
        for count in [4, 6, 8] {
            let shape = Shape { count, radius: 190. };
            for slice in 0..count {
                let (x, y) = shape.label_position(slice);
                assert_eq!(shape.slice_at(x, y), Some(slice));
                assert!(shape.slice_path(slice, point(px(0.), px(0.)), PathBuilder::fill()).is_some());
            }
        }
    }
}
