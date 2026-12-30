use crate::style::*;
use gpui::*;
use super::measure::{Measure, Spot};

const CAP: f32 = 6.;
const ARM: f32 = 26.;
const STEPS: usize = 24;

#[derive(Clone, Copy, PartialEq)]
pub enum Look {
    Live,
    Kept,
    Gap,
}

pub fn drawn(measures: Vec<(Measure, Look)>) -> impl IntoElement {
    canvas(
        |_, _, _| (),
        move |bounds, _, window, _| {
            for (measure, look) in &measures {
                paint(measure, *look, bounds.origin, window);
            }
        },
    )
    .absolute()
    .inset_0()
    .size_full()
}

fn paint(measure: &Measure, look: Look, origin: Point<Pixels>, window: &mut Window) {
    let scale = window.scale_factor();
    let place = |spot: Spot| origin + local(spot, scale);
    let color = match look {
        Look::Live => highlight_color(),
        Look::Kept => accent_color(),
        Look::Gap => caution_color(),
    };
    match *measure {
        Measure::Area([left, top, width, height]) => {
            let area = Bounds::from_corners(
                place([left, top]),
                place([left + width, top + height]),
            );
            window.paint_quad(fill(area, faded(color, 0x24)));
            let edges = [(2., rgba(0x000000a0)), (1., rgb(color)), (0., rgb(color))];
            for (away, color) in edges {
                window.paint_quad(outline(area.dilate(px(away)), color, BorderStyle::Solid));
            }
        }
        Measure::Line(from, to) => {
            let (from, to) = (place(from), place(to));
            stroke(&[from, to], color, window);
            for end in [from, to] {
                stroke(&cap(from, to, end), color, window);
            }
        }
        Measure::Space([x, y], [left, top, right, bottom]) => {
            let across = [place([left, y]), place([right, y])];
            let down = [place([x, top]), place([x, bottom])];
            for [from, to] in [across, down] {
                stroke(&[from, to], color, window);
                for end in [from, to] {
                    stroke(&cap(from, to, end), color, window);
                }
            }
        }
        Measure::Angle([first, corner, last]) => {
            let (first, corner, last) = (place(first), place(corner), place(last));
            stroke(&[first, corner, last], color, window);
            if first != corner && last != corner {
                stroke(&arc(first, corner, last), color, window);
            }
        }
    }
}

pub fn local(spot: Spot, scale: f32) -> Point<Pixels> {
    point(px(spot[0] as f32 / scale), px(spot[1] as f32 / scale))
}

fn cap(from: Point<Pixels>, to: Point<Pixels>, end: Point<Pixels>) -> [Point<Pixels>; 2] {
    let way = to - from;
    let (across, down) = (f32::from(way.x), f32::from(way.y));
    let length = across.hypot(down).max(1.);
    let side = point(px(-down / length * CAP), px(across / length * CAP));
    [end - side, end + side]
}

fn arc(first: Point<Pixels>, corner: Point<Pixels>, last: Point<Pixels>) -> Vec<Point<Pixels>> {
    let direction = |end: Point<Pixels>| {
        let way = end - corner;
        f32::from(way.y).atan2(f32::from(way.x))
    };
    let (start, mut turn) = (direction(first), direction(last) - direction(first));
    let half = std::f32::consts::PI;
    if turn > half {
        turn -= 2. * half;
    } else if turn < -half {
        turn += 2. * half;
    }
    let spot = |step: usize| {
        let angle = start + turn * step as f32 / STEPS as f32;
        corner + point(px(angle.cos() * ARM), px(angle.sin() * ARM))
    };
    (0..=STEPS).map(spot).collect()
}

fn stroke(spots: &[Point<Pixels>], color: u32, window: &mut Window) {
    for (width, color) in [(4., rgba(0x000000a0)), (2., rgb(color))] {
        let mut line = PathBuilder::stroke(px(width));
        let Some((first, rest)) = spots.split_first() else {
            return;
        };
        line.move_to(*first);
        for spot in rest {
            line.line_to(*spot);
        }
        if let Ok(line) = line.build() {
            window.paint_path(line, color);
        }
    }
}
