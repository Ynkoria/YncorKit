use super::numbers::numbers;
use super::tags::Tag;
use crate::{Cap, FillRule, Join, Pen, Transform, at};

#[derive(Clone)]
pub(super) struct Look {
    fill: f32,
    fill_part: f32,
    stroke: f32,
    stroke_part: f32,
    whole: f32,
    shown: bool,
    pub rule: FillRule,
    pub pen: Pen,
    pub dashes: Vec<f32>,
}

impl Default for Look {
    fn default() -> Self {
        Self {
            fill: 1.,
            fill_part: 1.,
            stroke: 0.,
            stroke_part: 1.,
            whole: 1.,
            shown: true,
            rule: FillRule::NonZero,
            pen: Pen { width: 1., cap: Cap::Butt, join: Join::Miter, miter_limit: 4. },
            dashes: Vec::new(),
        }
    }
}

impl Look {
    pub fn with(mut self, tag: &Tag) -> Self {
        for (name, value) in &tag.values {
            self.set(name, value.trim());
        }
        for line in tag.value("style").unwrap_or_default().split(';') {
            if let Some((name, value)) = line.split_once(':') {
                self.set(name.trim(), value.trim());
            }
        }
        self
    }

    pub fn fill_strength(&self) -> f32 {
        if self.shown { self.fill * self.fill_part * self.whole } else { 0. }
    }

    pub fn stroke_strength(&self) -> f32 {
        if self.shown { self.stroke * self.stroke_part * self.whole } else { 0. }
    }

    fn set(&mut self, name: &str, value: &str) {
        let first = numbers(value).first().copied();
        let part = first.map(|part| if value.ends_with('%') { part / 100. } else { part }.clamp(0., 1.));
        match name {
            "fill" => self.fill = strength(value).unwrap_or(self.fill),
            "stroke" => self.stroke = strength(value).unwrap_or(self.stroke),
            "fill-opacity" => self.fill_part = part.unwrap_or(self.fill_part),
            "stroke-opacity" => self.stroke_part = part.unwrap_or(self.stroke_part),
            "opacity" => self.whole *= part.unwrap_or(1.),
            "display" if value == "none" => self.whole = 0.,
            "visibility" if value != "inherit" => self.shown = value == "visible",
            "fill-rule" if value == "evenodd" => self.rule = FillRule::EvenOdd,
            "fill-rule" if value == "nonzero" => self.rule = FillRule::NonZero,
            "stroke-width" => self.pen.width = first.unwrap_or(self.pen.width),
            "stroke-miterlimit" => self.pen.miter_limit = first.unwrap_or(self.pen.miter_limit),
            "stroke-dasharray" => {
                self.dashes = numbers(value);
                if self.dashes.len() % 2 == 1 {
                    self.dashes.extend_from_within(..);
                }
            }
            "stroke-linecap" => match value {
                "butt" => self.pen.cap = Cap::Butt,
                "round" => self.pen.cap = Cap::Round,
                "square" => self.pen.cap = Cap::Square,
                _ => {}
            },
            "stroke-linejoin" => match value {
                "miter" => self.pen.join = Join::Miter,
                "round" => self.pen.join = Join::Round,
                "bevel" => self.pen.join = Join::Bevel,
                _ => {}
            },
            _ => {}
        }
    }
}

fn strength(color: &str) -> Option<f32> {
    let part = |digits: &str, most: f32| u8::from_str_radix(digits, 16).ok().map(|part| f32::from(part) / most);
    match color {
        "inherit" => None,
        "none" | "transparent" => Some(0.),
        _ if color.starts_with('#') && color.is_ascii() => match color.len() {
            5 => part(&color[4..], 15.),
            9 => part(&color[7..], 255.),
            _ => Some(1.),
        },
        _ if color.starts_with("rgba(") || color.starts_with("hsla(") => {
            let last = color.trim_end_matches(')').rsplit(',').next()?;
            numbers(last).first().map(|part| part.clamp(0., 1.))
        }
        _ => Some(1.),
    }
}

pub(super) fn transform(text: &str) -> Transform {
    let mut whole = Transform::default();
    for step in text.split(')') {
        let Some((name, values)) = step.split_once('(') else {
            continue;
        };
        let values = numbers(values);
        let step = match (name.trim_matches(|letter: char| !letter.is_ascii_alphabetic()), &*values) {
            ("translate", [x, rest @ ..]) => Transform::translation(*x, rest.first().copied().unwrap_or_default()),
            ("scale", [x, rest @ ..]) => Transform::scale(*x, rest.first().copied().unwrap_or(*x)),
            ("rotate", [turn]) => Transform::rotation(turn.to_radians()),
            ("rotate", [turn, x, y]) => Transform::translation(-x, -y)
                .then(Transform::rotation(turn.to_radians()))
                .then(Transform::translation(*x, *y)),
            ("skewX", [turn]) => Transform::new(at(1., 0.), at(turn.to_radians().tan(), 1.), at(0., 0.)),
            ("skewY", [turn]) => Transform::new(at(1., turn.to_radians().tan()), at(0., 1.), at(0., 0.)),
            ("matrix", [a, b, c, d, e, f]) => Transform::new(at(*a, *b), at(*c, *d), at(*e, *f)),
            _ => continue,
        };
        whole = step.then(whole);
    }
    whole
}
