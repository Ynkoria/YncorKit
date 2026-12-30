use gpui::*;
use super::super::Shape;

const CORNER: f32 = 12.;
const CORNER_STEPS: usize = 6;
const AROUND: f32 = 13.;
const DOT: f32 = 4.;

type Spot = (f32, f32);

pub fn view(
    shape: Shape,
    slice: usize,
    (x, y): Spot,
    target: Point<Pixels>,
    color: u32,
    progress: f32,
) -> impl IntoElement {
    let target = (f32::from(target.x), f32::from(target.y));
    let line = rounded(&route(shape, slice, (x, y), target));
    canvas(
        |_, _, _| (),
        move |bounds, _, window, _| {
            let shown = beginning(&line, progress);
            let place = |(x, y): Spot| bounds.origin + point(px(x), px(y));
            let mut path = PathBuilder::stroke(px(2.));
            for (index, spot) in shown.iter().enumerate() {
                if index == 0 {
                    path.move_to(place(*spot));
                } else {
                    path.line_to(place(*spot));
                }
            }
            if let Ok(path) = path.build() {
                window.paint_path(path, rgb(color));
            }
            for spot in [shown.first(), shown.last()].into_iter().flatten() {
                let corner = place((spot.0 - DOT, spot.1 - DOT));
                let area = Bounds::new(corner, size(px(2. * DOT), px(2. * DOT)));
                window.paint_quad(fill(area, rgb(color)).corner_radii(px(DOT)));
            }
        },
    )
    .absolute()
    .inset_0()
    .size_full()
}

fn route(shape: Shape, slice: usize, (x, y): Spot, target: Spot) -> Vec<Spot> {
    let (away_x, away_y) = shape.edge_position(slice);
    let start = (x + away_x, y + away_y);
    let toward = if target.0 > x { 1. } else { -1. };
    let bend = target.0 - toward * 14.;
    if away_x * toward > 0.4 * shape.radius {
        return vec![start, (bend, start.1), (bend, target.1), target];
    }
    let side = if away_y > 0. { 1. } else { -1. };
    let level = y + side * (shape.radius + AROUND);
    vec![start, (start.0, level), (bend, level), (bend, target.1), target]
}

fn length(from: Spot, to: Spot) -> f32 {
    (to.0 - from.0).hypot(to.1 - from.1)
}

fn between(from: Spot, to: Spot, part: f32) -> Spot {
    (from.0 + (to.0 - from.0) * part, from.1 + (to.1 - from.1) * part)
}

fn rounded(spots: &[Spot]) -> Vec<Spot> {
    let mut line = Vec::new();
    for (index, spot) in spots.iter().enumerate() {
        let neighbors = index.checked_sub(1).and_then(|last| spots.get(last)).zip(spots.get(index + 1));
        let Some((before, after)) = neighbors else {
            line.push(*spot);
            continue;
        };
        let (first, second) = (length(*spot, *before), length(*spot, *after));
        let corner = CORNER.min(first / 2.).min(second / 2.);
        if corner < 0.5 {
            line.push(*spot);
            continue;
        }
        let enter = between(*spot, *before, corner / first);
        let leave = between(*spot, *after, corner / second);
        line.extend((0..=CORNER_STEPS).map(|step| {
            let part = step as f32 / CORNER_STEPS as f32;
            between(between(enter, *spot, part), between(*spot, leave, part), part)
        }));
    }
    line
}

fn beginning(line: &[Spot], part: f32) -> Vec<Spot> {
    let total: f32 = line.windows(2).map(|ends| length(ends[0], ends[1])).sum();
    let mut left = total * part.clamp(0., 1.);
    let mut shown: Vec<_> = line.first().copied().into_iter().collect();
    for ends in line.windows(2) {
        let step = length(ends[0], ends[1]);
        if step > left {
            shown.push(between(ends[0], ends[1], left / step));
            break;
        }
        left -= step;
        shown.push(ends[1]);
    }
    shown
}

#[cfg(test)]
mod tests {
    use super::{Shape, beginning, length, rounded, route};

    #[test]
    fn the_line_never_crosses_the_wheel() {
        for count in [4, 6, 8] {
            let shape = Shape { count, radius: 190., center: 1. };
            for (slice, target) in (0..count).flat_map(|slice| [(slice, 460.), (slice, -40.)]) {
                let line = rounded(&route(shape, slice, (212., 250.), (target, 94.)));
                for spot in &line {
                    assert!(length(*spot, (212., 250.)) > 188., "{count} {slice} {spot:?}");
                }
                assert_eq!(line.last(), Some(&(target, 94.)));
            }
        }
    }

    #[test]
    fn half_of_the_line_is_shown_half_way() {
        let shown = beginning(&[(0., 0.), (10., 0.), (10., 10.)], 0.75);
        assert_eq!(shown, [(0., 0.), (10., 0.), (10., 5.)]);
    }
}
