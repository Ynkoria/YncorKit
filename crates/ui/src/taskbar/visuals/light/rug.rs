use crate::taskbar::visuals::kit::{near, unit, wide, wrap};
use crate::taskbar::visuals::{Ink, Pen, Stage, Tones, Visual, WHITE};
use std::collections::VecDeque;
use yncorkit_audio::Sound;

const EACH: f32 = 48.;
const KNOT: f32 = 3.;
const MIDDLE: f32 = 24.;
const ZIGZAG: u32 = 1;
const MEDALLION: u32 = 2;

#[derive(Default)]
pub struct Rug {
    levels: VecDeque<f32>,
    shift: f32,
    first: u32,
}

fn lozenge(pen: &mut Pen, x: f32, rows: i32, ink: Ink) {
    for row in 0..rows {
        let (wide, away) = ((rows - row) as f32 * KNOT * 2. - KNOT, row as f32 * KNOT);
        pen.tile([x - wide / 2., MIDDLE - away - KNOT / 2., wide, KNOT], ink);
        if row > 0 {
            pen.tile([x - wide / 2., MIDDLE + away - KNOT / 2., wide, KNOT], ink);
        }
    }
}

fn star(pen: &mut Pen, x: f32, rows: i32, ink: Ink) {
    lozenge(pen, x, rows, ink);
    let side = (rows as f32 * 0.62).round() * 2. * KNOT + KNOT;
    pen.tile([x - side / 2., MIDDLE - side / 2., side, side], ink);
}

fn zigzag(pen: &mut Pen, x: f32, level: f32, power: f32, [dark, first, second]: [Ink; 3]) {
    for (line, ink) in [first, second, WHITE.mix(first, 0.45)].into_iter().enumerate() {
        let thick = 1. + (level * if line == 1 { 2. } else { 1. }).round();
        let shade = dark.mix(ink, power * if line == 2 { 0.95 } else { 0.85 });
        for knot in 0..16 {
            let down = if knot < 8 { knot } else { 15 - knot } as f32 * KNOT;
            let y = down + MIDDLE - 13.5 + (line as f32 - 1.) * 10.5;
            pen.tile([x - MIDDLE + knot as f32 * KNOT, y - thick * KNOT / 2., KNOT, thick * KNOT], shade);
        }
    }
}

impl Visual for Rug {
    fn step(&mut self, sound: &Sound, stage: &Stage) {
        self.levels.resize((stage.width / EACH).ceil() as usize + 2, 0.);
        self.shift += stage.pace() * sound.power * 38.;
        while self.shift >= EACH {
            self.shift -= EACH;
            self.first = self.first.wrapping_add(1);
            let last = self.levels.back().copied().unwrap_or_default();
            self.levels.pop_front();
            self.levels.push_back(last);
        }
        for (place, level) in self.levels.iter_mut().enumerate() {
            let at = unit((place as f32 * EACH - self.shift) / stage.width) * 0.9;
            *level = near(*level, unit(wide(sound, at) * 1.25), stage.passed, stage.choose(0.13, 0.7));
        }
    }

    fn paint(&self, _: &Sound, stage: &Stage, tones: &Tones, pen: &mut Pen) {
        let (width, height) = (stage.width, stage.height);
        let dark = tones.0[0].dark(0.8);
        pen.rect([0., 0., width, height], 0., tones.0[2].dark(0.72));
        for (place, level) in self.levels.iter().enumerate() {
            let x = place as f32 * EACH - self.shift + MIDDLE;
            if x > width + EACH {
                break;
            }
            let number = (self.first % 1000) as f32 + place as f32;
            let first = tones.at(wrap(number * 0.31, 1.));
            let second = tones.at(wrap(number * 0.31 + 0.45, 1.));
            let (rows, power) = (2 + (level * 4.4).round() as i32, 0.5 + 0.5 * unit(level * 1.3));
            if stage.variant == ZIGZAG {
                zigzag(pen, x, *level, power, [dark, first, second]);
                continue;
            }
            let motif = if stage.variant == MEDALLION { star } else { lozenge };
            motif(pen, x, 7, dark.mix(first, power * if stage.variant == MEDALLION { 0.85 } else { 0.8 }));
            motif(pen, x, 6, dark);
            motif(pen, x, rows.min(5), dark.mix(second, power));
            if rows > 2 {
                motif(pen, x, (rows - 2).min(3), second.light(0.75));
            }
            let edge = dark.mix(second, 0.35 + 0.5 * power);
            for row in 0..4 {
                let wide = (4 - row) as f32 * KNOT * 2. - KNOT;
                let away = row as f32 * KNOT;
                pen.tile([x + MIDDLE - wide / 2., 3. + away, wide, KNOT], edge);
                pen.tile([x + MIDDLE - wide / 2., height - 6. - away, wide, KNOT], edge);
            }
        }
        for y in [0., height - 3.] {
            pen.tile([0., y, width, 3.], dark);
            let mut x = -wrap(self.shift, 12.);
            while x < width {
                pen.tile([x, y, 6., 3.], tones.0[1].dark(0.2));
                x += 12.;
            }
        }
    }
}
