use std::collections::HashMap;
use super::shape::{Shape, average};

const FAINTEST: f32 = 40.;

pub struct Picture {
    pub width: usize,
    pub height: usize,
    ink: Vec<f32>,
}

impl Picture {
    pub fn from_pixels(width: usize, height: usize, pixels: &[u8]) -> Self {
        let levels: Vec<_> = pixels.chunks_exact(4).map(brightness).collect();
        let mut counts = HashMap::new();
        for level in &levels {
            *counts.entry(*level as u8).or_insert(0usize) += 1;
        }
        let common = counts.into_iter().max_by_key(|(_, count)| *count);
        let background = common.map_or(0., |(level, _)| f32::from(level));
        let distance = |level: &f32| (level - background).abs();
        let strongest = levels.iter().map(distance).fold(FAINTEST, f32::max);
        let ink = levels.iter().map(|level| distance(level) / strongest).collect();
        Self { width, height, ink }
    }

    pub fn shrink(&self, shape: &Shape, scale: f32, shift: (f32, f32)) -> Self {
        let width = (shape.width() / scale).ceil() as usize + 2;
        let height = (shape.height() / scale).ceil() as usize + 2;
        let left = shape.left as f32 - (1. - shift.0) * scale;
        let top = shape.top as f32 - (1. - shift.1) * scale;
        let range = |start: f32, place: usize| {
            let start = start + place as f32 * scale;
            (start.max(0.), (start + scale).max(0.))
        };
        let ink = (0..width * height)
            .map(|place| average(self, range(left, place % width), range(top, place / width)))
            .collect();
        Self { width, height, ink }
    }

    pub fn ink(&self, x: usize, y: usize) -> f32 {
        if x >= self.width {
            return 0.;
        }
        self.ink.get(y * self.width + x).copied().unwrap_or(0.)
    }
}

fn brightness(pixel: &[u8]) -> f32 {
    match pixel {
        [blue, green, red, ..] => {
            0.114 * f32::from(*blue) + 0.587 * f32::from(*green) + 0.299 * f32::from(*red)
        }
        _ => 0.,
    }
}
