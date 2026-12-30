use super::numbers::numbers;
use super::steps;
use super::tags::Tag;
use crate::{Path, at};

const CLOSE: f32 = 0.002;

pub(super) fn shape(tag: &Tag) -> Option<Path> {
    let number = |name: &str| tag.value(name).and_then(|text| numbers(text).first().copied());
    let known = |name: &str| number(name).unwrap_or_default();
    match tag.name {
        "path" => tag.value("d").map(steps::path),
        "rect" => {
            let (width, height) = (number("width")?, number("height")?);
            let across = number("rx").or_else(|| number("ry")).unwrap_or_default().clamp(0., width.max(0.) / 2.);
            let down = number("ry").or_else(|| number("rx")).unwrap_or_default().clamp(0., height.max(0.) / 2.);
            (width > 0. && height > 0.).then(|| rect([known("x"), known("y"), width, height], across, down))
        }
        "circle" => Some(ellipse(known("cx"), known("cy"), known("r"), known("r"))),
        "ellipse" => Some(ellipse(known("cx"), known("cy"), known("rx"), known("ry"))),
        "line" => Some(lines(&[known("x1"), known("y1"), known("x2"), known("y2")])),
        "polyline" => tag.value("points").map(|points| lines(&numbers(points))),
        "polygon" => tag.value("points").map(|points| {
            let mut path = lines(&numbers(points));
            path.close();
            path
        }),
        _ => None,
    }
}

fn rect([x, y, width, height]: [f32; 4], across: f32, down: f32) -> Path {
    let (right, bottom) = (x + width, y + height);
    let mut path = Path::default();
    let corner = |path: &mut Path, x: f32, y: f32| {
        path.arc_to(at(across, down), 0., (false, true), at(x, y), CLOSE);
    };
    path.move_to(at(x + across, y));
    path.line_to(at(right - across, y));
    corner(&mut path, right, y + down);
    path.line_to(at(right, bottom - down));
    corner(&mut path, right - across, bottom);
    path.line_to(at(x + across, bottom));
    corner(&mut path, x, bottom - down);
    path.line_to(at(x, y + down));
    corner(&mut path, x + across, y);
    path.close();
    path
}

fn ellipse(x: f32, y: f32, across: f32, down: f32) -> Path {
    let mut path = Path::default();
    if across > 0. && down > 0. {
        path.move_to(at(x + across, y));
        for end in [x - across, x + across] {
            path.arc_to(at(across, down), 0., (false, true), at(end, y), CLOSE);
        }
        path.close();
    }
    path
}

fn lines(places: &[f32]) -> Path {
    let mut path = Path::default();
    for (index, place) in places.chunks_exact(2).enumerate() {
        let place = at(place[0], place[1]);
        if index == 0 {
            path.move_to(place);
        } else {
            path.line_to(place);
        }
    }
    path
}
