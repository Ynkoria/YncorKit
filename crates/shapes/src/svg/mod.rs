mod numbers;
mod parts;
mod steps;
mod style;
mod tags;

use crate::{FillRule, Path, Transform, coverage, dashed, outline};
use numbers::numbers;
use parts::shape;
use style::{Look, transform};
use tags::{Tag, tags};

const HIDDEN: [&str; 9] =
    ["clipPath", "defs", "filter", "linearGradient", "marker", "mask", "pattern", "radialGradient", "symbol"];

struct Part {
    path: Path,
    look: Look,
    place: Transform,
}

pub struct Picture {
    pub width: f32,
    pub height: f32,
    parts: Vec<Part>,
}

impl Picture {
    pub fn read(text: &str) -> Option<Self> {
        let mut frame: Option<(f32, f32)> = None;
        let mut parts = Vec::new();
        let mut open = vec![(Look::default(), Transform::default())];
        let mut hidden = 0;
        for tag in tags(text) {
            if tag.closes {
                if hidden > 0 {
                    hidden -= 1;
                } else if open.len() > 1 {
                    open.pop();
                }
                continue;
            }
            if hidden > 0 || HIDDEN.contains(&tag.name) {
                hidden += usize::from(!tag.is_empty);
                continue;
            }
            let (look, place) = open.last().cloned().unwrap_or_default();
            let look = look.with(&tag);
            let mut place = tag.value("transform").map_or(place, |text| transform(text).then(place));
            if frame.is_none() {
                let (width, height, fit) = (tag.name == "svg").then(|| size(&tag)).flatten()?;
                frame = Some((width, height));
                place = fit.then(place);
            } else if let Some(path) = shape(&tag) {
                parts.push(Part { path, look: look.clone(), place });
            }
            if !tag.is_empty {
                open.push((look, place));
            }
        }
        let (width, height) = frame?;
        Some(Self { width, height, parts })
    }

    pub fn mask(&self, width: usize, height: usize) -> Vec<u8> {
        let fit = Transform::scale(width as f32 / self.width, height as f32 / self.height);
        let mut mask = vec![0_f32; width * height];
        let mut lay = |path: &Path, rule: FillRule, strength: f32| {
            if strength > 0. {
                let covered = coverage(path, rule, width, height);
                for (pixel, part) in mask.iter_mut().zip(covered) {
                    *pixel += part.min(1.) * strength * (1. - *pixel);
                }
            }
        };
        for part in &self.parts {
            let (look, place) = (&part.look, part.place.then(fit));
            lay(&part.path.clone().transformed(place), look.rule, look.fill_strength());
            if look.stroke_strength() > 0. {
                let grown = place.size().max(1e-3);
                let line = part.path.clone().transformed(Transform::scale(grown, grown));
                let lengths: Vec<f32> = look.dashes.iter().map(|length| length * grown).collect();
                let line = dashed(&line, &lengths).unwrap_or(line);
                let pen = crate::Pen { width: look.pen.width * grown, ..look.pen };
                let back = Transform::scale(grown.recip(), grown.recip());
                let line = outline(&line, &pen).transformed(back.then(place));
                lay(&line, FillRule::NonZero, look.stroke_strength());
            }
        }
        mask.into_iter().map(|part| (part * 255. + 0.5) as u8).collect()
    }
}

fn size(tag: &Tag) -> Option<(f32, f32, Transform)> {
    let view = tag.value("viewBox").map(numbers).filter(|view| view.len() == 4 && view[2] > 0. && view[3] > 0.);
    let side = |name: &str| {
        let text = tag.value(name).filter(|text| !text.ends_with('%'))?;
        numbers(text).first().copied().filter(|side| *side > 0.)
    };
    let (width, height) = (side("width"), side("height"));
    let Some(view) = view else {
        return Some((width?, height?, Transform::default()));
    };
    let (width, height) = match (width, height) {
        (Some(width), None) => (width, width * view[3] / view[2]),
        (None, Some(height)) => (height * view[2] / view[3], height),
        (width, height) => (width.unwrap_or(view[2]), height.unwrap_or(view[3])),
    };
    let (mut across, mut down) = (width / view[2], height / view[3]);
    if tag.value("preserveAspectRatio") != Some("none") {
        across = across.min(down);
        down = across;
    }
    let shift = ((width - view[2] * across) / 2., (height - view[3] * down) / 2.);
    let fit = Transform::translation(-view[0], -view[1])
        .then(Transform::scale(across, down))
        .then(Transform::translation(shift.0, shift.1));
    Some((width, height, fit))
}

#[cfg(test)]
mod tests;
