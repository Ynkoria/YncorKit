use super::{Ink, Pen, Stage};
use yncorkit_audio::Sound;

pub fn unit(value: f32) -> f32 {
    value.clamp(0., 1.)
}

pub fn mix(first: f32, last: f32, part: f32) -> f32 {
    first + (last - first) * part
}

pub fn near(old: f32, new: f32, passed: f32, time: f32) -> f32 {
    old + (new - old) * (1. - (-passed / time).exp())
}

pub fn wrap(value: f32, turn: f32) -> f32 {
    value.rem_euclid(turn)
}

pub fn life(sound: &Sound) -> f32 {
    unit(sound.power * 3.4 - 0.04)
}

pub fn wide(sound: &Sound, at: f32) -> f32 {
    (sound.band(at - 0.03) + sound.band(at) + sound.band(at + 0.03)) / 3.
}

pub fn part_of(place: usize, count: usize) -> f32 {
    if count > 1 { place as f32 / (count - 1) as f32 } else { 0. }
}

impl Stage<'_> {
    pub fn choose(&self, lively: f32, calm: f32) -> f32 {
        if self.is_calm { calm } else { lively }
    }

    pub fn pace(&self) -> f32 {
        self.passed * self.choose(1., 0.45)
    }

    pub fn count(&self, each: f32, least: usize) -> usize {
        ((self.width / each).round() as usize).max(least)
    }
}

pub fn sprite(pen: &mut Pen, rows: &[&str], [x, y]: [f32; 2], side: f32, ink: impl Fn(u8) -> Ink) {
    for (line, row) in rows.iter().enumerate() {
        let cells = row.as_bytes();
        let mut from = 0;
        while from < cells.len() {
            let kind = cells[from];
            let long = cells[from..].iter().take_while(|cell| **cell == kind).count();
            if kind != b'.' {
                let area = [x + from as f32 * side, y + line as f32 * side, long as f32 * side, side];
                pen.tile(area, ink(kind));
            }
            from += long;
        }
    }
}
