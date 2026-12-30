use crate::style::*;
use gpui::*;
use std::collections::VecDeque;

const POINTS: usize = 40;

#[derive(Clone, Default)]
pub struct Series(VecDeque<f32>);

impl Series {
    pub fn add(&mut self, value: f32) {
        if self.0.len() == POINTS {
            self.0.pop_front();
        }
        self.0.push_back(value.max(0.));
    }

    pub fn latest(&self) -> Option<f32> {
        self.0.back().copied()
    }

    pub fn largest(&self) -> f32 {
        self.0.iter().copied().fold(0., f32::max)
    }
}

pub fn graph(series: Series, top: f32, color: u32) -> impl IntoElement {
    canvas(
        |_, _, _| (),
        move |bounds, _, window, _| {
            let (width, height) = (f32::from(bounds.size.width), f32::from(bounds.size.height));
            let step = width / (POINTS - 1) as f32;
            let start = (POINTS - series.0.len()) as f32 * step;
            let spots: Vec<_> = series
                .0
                .iter()
                .enumerate()
                .map(|(index, value)| {
                    let part = (value / top.max(f32::EPSILON)).clamp(0., 1.);
                    let y = 1. + (height - 2.) * (1. - part);
                    bounds.origin + point(px(start + index as f32 * step), px(y))
                })
                .collect();
            let (Some(first), Some(last)) = (spots.first(), spots.last()) else {
                return;
            };
            if spots.len() < 2 {
                return;
            }
            let bottom = bounds.origin.y + bounds.size.height;
            let mut area = PathBuilder::fill();
            area.move_to(point(first.x, bottom));
            spots.iter().for_each(|spot| area.line_to(*spot));
            area.line_to(point(last.x, bottom));
            area.close();
            if let Ok(area) = area.build() {
                window.paint_path(area, blend(180., faded(color, 0x58), faded(color, 0x08)));
            }
            let mut line = PathBuilder::stroke(px(1.6));
            line.move_to(*first);
            spots.iter().skip(1).for_each(|spot| line.line_to(*spot));
            if let Ok(line) = line.build() {
                window.paint_path(line, rgb(color));
            }
        },
    )
    .size_full()
}

#[cfg(test)]
mod tests {
    use super::{POINTS, Series};

    #[test]
    fn only_the_newest_points_stay() {
        let mut series = Series::default();
        for value in 0..100 {
            series.add(value as f32);
        }
        assert_eq!((series.0.len(), series.0[0]), (POINTS, 60.));
        assert_eq!((series.latest(), series.largest()), (Some(99.), 99.));
    }
}
