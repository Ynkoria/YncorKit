use crate::style::corner_scale;
use gpui::*;
use super::opening::Part;
use std::f32::consts::{FRAC_PI_2, PI, TAU};

const CENTER: f32 = 0.325;
const SPACE: f32 = 0.08;
const ICON: f32 = 0.54;
const GAP: f32 = 0.034;
const CORNER: f32 = 0.075;

#[derive(Clone, Copy, Debug)]
pub struct Shape {
    pub count: usize,
    pub radius: f32,
    pub center: f32,
}

impl Shape {
    pub fn center_radius(self) -> f32 {
        self.radius * CENTER * self.center
    }

    pub fn inner_radius(self) -> f32 {
        self.center_radius() + self.radius * SPACE
    }

    pub fn is_center(self, x: f32, y: f32) -> bool {
        x.hypot(y) <= self.center_radius()
    }

    pub fn is_inside(self, x: f32, y: f32) -> bool {
        x.hypot(y) <= self.radius
    }

    pub fn slice_at(self, x: f32, y: f32) -> Option<usize> {
        if x.hypot(y) < self.inner_radius() {
            return None;
        }
        let turn = (y.atan2(x) + FRAC_PI_2).rem_euclid(TAU) / TAU;
        Some((turn * self.count as f32).round() as usize % self.count)
    }

    pub fn label_position(self, slice: usize) -> (f32, f32) {
        self.icon_position(slice, self.radius, Part::OPEN)
    }

    pub fn icon_position(self, slice: usize, edge: f32, part: Part) -> (f32, f32) {
        let angle = self.direction(slice) + part.turn;
        let inner = self.inner_radius();
        let distance = inner + (edge - inner) * ICON * part.reach;
        (distance * angle.cos(), distance * angle.sin())
    }

    pub fn edge_position(self, slice: usize) -> (f32, f32) {
        let angle = self.direction(slice);
        (self.radius * angle.cos(), self.radius * angle.sin())
    }

    pub fn half_angle(self, distance: f32) -> f32 {
        PI / self.count as f32 - (self.radius * GAP / distance).asin()
    }

    pub fn direction(self, slice: usize) -> f32 {
        slice as f32 * TAU / self.count as f32 - FRAC_PI_2
    }

    pub fn slice_path(
        self,
        slice: usize,
        part: Part,
        center: Point<Pixels>,
        mut path: PathBuilder,
    ) -> Option<Path> {
        let inner = self.inner_radius();
        let outer = inner + (self.radius - inner) * part.reach;
        let corner = self.radius * CORNER * corner_scale().min(2.2);
        let corner = corner.min((outer - inner) * 0.45);
        if outer - inner < 1. {
            return None;
        }
        let at = |radius: f32, angle: f32| {
            center + point(px(radius * angle.cos()), px(radius * angle.sin()))
        };
        let round = |radius| point(px(radius), px(radius));
        let toward = |from: Point<Pixels>, to: Point<Pixels>| {
            let way = to - from;
            from + way * (corner / (outer - inner))
        };
        let direction = self.direction(slice) + part.turn;
        let outer_half = self.half_angle(outer);
        let inner_half = self.half_angle(inner);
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
    use super::{Part, Shape};

    #[test]
    fn slices_are_found_by_direction() {
        let shape = Shape {
            count: 6,
            radius: 100.,
            center: 1.,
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
        for (count, center) in [4, 6, 8].into_iter().flat_map(|count| [0.7, 1., 1.3].map(|center| (count, center))) {
            let shape = Shape { count, radius: 190., center };
            for slice in 0..count {
                let (x, y) = shape.label_position(slice);
                assert_eq!(shape.slice_at(x, y), Some(slice));
                assert!(shape.slice_path(slice, Part::OPEN, point(px(0.), px(0.)), PathBuilder::fill()).is_some());
            }
        }
    }
}
