use gpui::*;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Drag {
    pub start: Point<Pixels>,
    pub end: Point<Pixels>,
    pub is_active: bool,
}

impl Drag {
    pub fn new(at: Point<Pixels>) -> Self {
        Self {
            start: at,
            end: at,
            is_active: true,
        }
    }

    pub fn area(&self) -> Bounds<Pixels> {
        let (start, end) = (self.start, self.end);
        Bounds::from_corners(
            point(start.x.min(end.x), start.y.min(end.y)),
            point(start.x.max(end.x), start.y.max(end.y)),
        )
    }

    pub fn screen_area(&self, scale: f32) -> [u32; 4] {
        let area = self.area();
        let edge = |value: Pixels| (f32::from(value).max(0.) * scale).round() as u32;
        let (left, top) = (edge(area.left()), edge(area.top()));
        [left, top, edge(area.right()) - left, edge(area.bottom()) - top]
    }

    pub fn follow(&mut self, at: Point<Pixels>, straight: bool) {
        self.end = at;
        if straight {
            let way = at - self.start;
            if way.x.abs() > way.y.abs() {
                self.end.y = self.start.y;
            } else {
                self.end.x = self.start.x;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use gpui::{point, px};
    use super::Drag;

    #[test]
    fn a_drag_in_any_direction_gives_the_same_area() {
        let mut drag = Drag::new(point(px(100.), px(80.)));
        drag.follow(point(px(20.), px(30.)), false);
        assert_eq!(drag.screen_area(1.5), [30, 45, 120, 75]);
        drag.follow(point(px(20.), px(70.)), true);
        assert_eq!(drag.screen_area(1.), [20, 80, 80, 0]);
    }
}
