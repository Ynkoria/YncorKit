use gpui::*;
use std::cell::RefCell;
use std::collections::HashMap;
use std::f32::consts::FRAC_PI_2;
use std::fmt::Write;
use std::rc::Rc;
use yncorkit_platform::outline::{Outline, Stroke, outline};
use crate::style::{font_size, script_font, text_color};
use super::opening::Part;
use super::Shape;

const EDGE: f32 = 0.93;
const SIDE: f32 = 0.05;
const LINE: f32 = 1.2;
const LETTER: f32 = 0.72;
const EASY_FIT: f32 = 0.88;
const SIZE: f32 = 13.;
const UPSIDE_DOWN: f32 = 0.1;
const KEPT: usize = 96;

thread_local! {
    static DRAWN: RefCell<HashMap<String, Rc<Words>>> = RefCell::new(HashMap::new());
}

#[derive(Default)]
struct Words {
    corner: [f32; 2],
    size: [f32; 2],
    inner_edge: f32,
    middle: f32,
    picture: Vec<u8>,
}

struct Line {
    outline: Outline,
    distance: f32,
}

pub struct Label {
    words: Rc<Words>,
    key: SharedString,
    shape: Shape,
    slice: usize,
}

impl Label {
    pub fn new(name: &str, shape: Shape, slice: usize, zoom: f32) -> Self {
        let size = f32::from(font_size(SIZE * zoom));
        let font = script_font();
        let Shape { count, radius, center } = shape;
        let key = format!("wheel/{slice}/{count}/{radius}/{center}/{size}/{font}/{name}");
        let words = DRAWN.with_borrow_mut(|drawn| {
            if drawn.len() >= KEPT && !drawn.contains_key(&key) {
                drawn.clear();
            }
            let draw = || Rc::new(Words::draw(name, &font, shape, slice, size));
            drawn.entry(key.clone()).or_insert_with(draw).clone()
        });
        Self { words, key: key.into(), shape, slice }
    }

    pub fn inner_edge(&self) -> f32 {
        self.words.inner_edge
    }

    pub fn paint(&self, center: Point<Pixels>, part: Part, zoom: f32, window: &mut Window, cx: &App) {
        let words = &self.words;
        let strength = part.strength * part.reach;
        if words.picture.is_empty() || strength <= 0. {
            return;
        }
        let [left, top] = words.corner;
        let bounds = Bounds {
            origin: center + point(px(left), px(top)),
            size: size(px(words.size[0]), px(words.size[1])),
        };
        let scale = window.scale_factor();
        let middle = center.scale(scale);
        let (x, y) = self.shape.edge_position(self.slice);
        let back = (part.reach - 1.) * (words.middle - self.shape.inner_radius()) / self.shape.radius;
        let place = TransformationMatrix::unit()
            .translate(middle)
            .rotate(radians(part.turn))
            .scale(size(zoom, zoom))
            .translate(point(px(x * back), px(y * back)).scale(scale))
            .translate(middle * -1.);
        let color = Hsla::from(rgb(text_color())).opacity(strength.min(1.));
        window
            .paint_svg(bounds, self.key.clone(), Some(&words.picture), place, color, cx)
            .ok();
    }
}

impl Words {
    fn draw(name: &str, font: &str, shape: Shape, slice: usize, wanted: f32) -> Self {
        let (size, mut lines) = arrange(name, font, shape, wanted);
        let angle = shape.direction(slice);
        let is_flipped = angle.sin() > UPSIDE_DOWN;
        if is_flipped {
            let distances: Vec<_> = lines.iter().rev().map(|line| line.distance).collect();
            lines.iter_mut().zip(distances).for_each(|(line, distance)| line.distance = distance);
        }
        let mut ink = Ink::default();
        for line in &lines {
            ink.write(line, size, angle, is_flipped);
        }
        let half = size * LETTER / 2.;
        let distances = || lines.iter().map(|line| line.distance);
        let inner = distances().fold(shape.radius * EDGE, f32::min);
        let outer = distances().fold(0., f32::max);
        let (corner, picture_size, picture) = ink.finish();
        Self {
            corner,
            size: picture_size,
            inner_edge: inner - half,
            middle: (inner + outer) / 2.,
            picture,
        }
    }
}

fn arrange(name: &str, font: &str, shape: Shape, wanted: f32) -> (f32, Vec<Line>) {
    let whole = set(&[name], font, shape, wanted);
    if whole.0 >= wanted * EASY_FIT {
        return whole;
    }
    name.char_indices()
        .filter(|(_, letter)| [' ', '-'].contains(letter))
        .map(|(at, letter)| name.split_at(at + letter.len_utf8()))
        .filter(|(first, last)| !first.trim().is_empty() && !last.trim().is_empty())
        .map(|(first, last)| set(&[first.trim(), last.trim()], font, shape, wanted))
        .fold(whole, |best, next| if next.0 > best.0 { next } else { best })
}

fn set(parts: &[&str], font: &str, shape: Shape, wanted: f32) -> (f32, Vec<Line>) {
    let first = shape.radius * EDGE - wanted * LINE / 2.;
    let lines: Vec<_> = parts
        .iter()
        .enumerate()
        .map(|(place, part)| Line {
            outline: outline(part, font).unwrap_or_default(),
            distance: first - place as f32 * wanted * LINE,
        })
        .collect();
    let size = lines.iter().fold(wanted, |size, line| {
        let fit = room(shape, line.distance) / line.outline.width.max(0.1);
        size.min(fit)
    });
    (size, lines)
}

fn room(shape: Shape, distance: f32) -> f32 {
    2. * (distance * shape.half_angle(distance) - shape.radius * SIDE)
}

struct Ink {
    path: String,
    low: [f32; 2],
    high: [f32; 2],
}

impl Default for Ink {
    fn default() -> Self {
        Self { path: String::new(), low: [f32::MAX; 2], high: [f32::MIN; 2] }
    }
}

impl Ink {
    fn write(&mut self, line: &Line, size: f32, angle: f32, is_flipped: bool) {
        let side = if is_flipped { -1. } else { 1. };
        let baseline = line.distance - side * size * LETTER / 2.;
        for letter in &line.outline.letters {
            let along = (letter.middle - line.outline.width / 2.) * size / line.distance;
            let direction = angle + side * along;
            let (sin, cos) = (direction + side * FRAC_PI_2).sin_cos();
            let start = [baseline * direction.cos(), baseline * direction.sin()];
            let at = |[x, y]: [f32; 2]| {
                [start[0] + (x * cos - y * sin) * size, start[1] + (x * sin + y * cos) * size]
            };
            for stroke in &letter.strokes {
                match *stroke {
                    Stroke::Start(to) => self.add('M', &[at(to)]),
                    Stroke::Line(to) => self.add('L', &[at(to)]),
                    Stroke::Curve(places) => self.add('C', &places.map(at)),
                    Stroke::End => self.path.push('Z'),
                }
            }
        }
    }

    fn add(&mut self, kind: char, places: &[[f32; 2]]) {
        self.path.push(kind);
        for place in places {
            for axis in 0..2 {
                self.low[axis] = self.low[axis].min(place[axis]);
                self.high[axis] = self.high[axis].max(place[axis]);
            }
            write!(self.path, "{:.3} {:.3} ", place[0], place[1]).ok();
        }
    }

    fn finish(self) -> ([f32; 2], [f32; 2], Vec<u8>) {
        if self.path.is_empty() {
            return Default::default();
        }
        let low = self.low.map(|edge| edge.floor() - 1.);
        let size = [0, 1].map(|axis| self.high[axis].ceil() + 1. - low[axis]);
        let picture = format!(
            r#"<svg xmlns="http://www.w3.org/2000/svg" width="{2}" height="{3}" viewBox="{0} {1} {2} {3}"><path d="{4}"/></svg>"#,
            low[0], low[1], size[0], size[1], self.path,
        );
        (low, size, picture.into_bytes())
    }
}

#[cfg(test)]
mod tests {
    use super::{Ink, SIZE, UPSIDE_DOWN, arrange};
    use crate::language::Translation;
    use crate::wheel::{APP_TOOLS, LARGEST_CENTER, SMALLEST_CENTER, Shape, WHEEL_TOOLS};
    use std::f32::consts::{PI, TAU};

    const FONT: &str = "Segoe UI Variable Text";

    fn names() -> Vec<String> {
        let tools = || APP_TOOLS.into_iter().chain(WHEEL_TOOLS);
        Translation::languages()
            .into_iter()
            .map(|(code, _)| Translation::new(code))
            .flat_map(|texts| tools().map(move |tool| texts.get(&format!("wheel.tool.{}", tool.name())).to_string()))
            .collect()
    }

    fn places(path: &str) -> Vec<(f32, f32)> {
        let numbers = |part: &str| -> Vec<f32> {
            part.split_whitespace().filter_map(|number| number.parse().ok()).collect()
        };
        path.split(['M', 'L', 'C', 'Z'])
            .flat_map(|part| numbers(part).chunks_exact(2).map(|at| (at[0], at[1])).collect::<Vec<_>>())
            .collect()
    }

    #[test]
    fn no_name_leaves_its_slice() {
        let names = names();
        let centers = [SMALLEST_CENTER, 100, LARGEST_CENTER].map(|center| center as f32 / 100.);
        for (count, center) in [4, 6, 8].into_iter().flat_map(|count| centers.map(|center| (count, center))) {
            let shape = Shape { count, radius: 190., center };
            for name in &names {
                let (size, lines) = arrange(name, FONT, shape, SIZE);
                assert!(size > 8.5, "{name} {count} {size}");
                for slice in 0..count {
                    let angle = shape.direction(slice);
                    let mut ink = Ink::default();
                    lines.iter().for_each(|line| ink.write(line, size, angle, angle.sin() > UPSIDE_DOWN));
                    for (x, y) in places(&ink.path) {
                        let distance = x.hypot(y);
                        let turn = (y.atan2(x) - angle + PI).rem_euclid(TAU) - PI;
                        assert!(distance < shape.radius * 0.975, "{name} {count} {distance}");
                        assert!(turn.abs() < shape.half_angle(distance), "{name} {count} {turn}");
                    }
                }
            }
        }
    }
}
