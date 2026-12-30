use crate::taskbar::visuals::kit::{near, part_of, unit};
use crate::taskbar::visuals::random::Random;
use crate::taskbar::visuals::{BLACK, Ink, Pen, Stage, Tones, Visual};
use std::f32::consts::{PI, TAU};
use yncorkit_audio::Sound;

const LETTERS: &[u8] = b"ABCDEFGHIJKLMNOPRSTUVYZ0123456789";
const STAR: char = '*';
const COLORED: u32 = 1;
const STARRY: u32 = 2;

pub struct Departures {
    key: (usize, u32),
    flaps: Vec<Flap>,
    random: Random,
}

#[derive(Clone, Copy)]
struct Flap {
    turned: f32,
    old: char,
    new: char,
    turns: u32,
    level: f32,
    taste: f32,
}

#[derive(Clone, Copy)]
struct Card {
    x: f32,
    y: f32,
    wide: f32,
    tall: f32,
    level: f32,
    ink: Ink,
}

impl Default for Departures {
    fn default() -> Self {
        Self { key: (0, 0), flaps: Vec::new(), random: Random::new(41) }
    }
}

fn rows_of(variant: u32) -> usize {
    if variant == COLORED { 3 } else { 1 }
}

impl Card {
    fn half(&self, sign: char, is_upper: bool, open: f32, tones: &Tones, pen: &mut Pen) {
        if open < 0.02 {
            return;
        }
        let Self { x, y, wide, tall, level, ink } = *self;
        let middle = y + tall / 2.;
        let half = (tall / 2. - 0.4) * open;
        let area = if is_upper { [x, middle - half - 0.4, wide, half] } else { [x, middle + 0.4, wide, half] };
        let face = match sign {
            '1' if tall < 20. => tones.0[0],
            '2' if tall < 20. => tones.0[1],
            '3' if tall < 20. => tones.0[2],
            _ => tones.0[2].dark(if tall < 20. { 0.8 } else { 0.82 }),
        };
        pen.within(area, |pen| {
            let card = [x, middle - tall / 2. * open, wide, tall * open];
            pen.fading(card, 2.6, face.light(if is_upper { 0.13 } else { 0.03 }), face.dark(0.12));
            if tall > 20. && !sign.is_whitespace() {
                let letter = ink.dark(0.35).mix(ink.light(0.4), unit(0.25 + level * 0.95));
                if sign == STAR {
                    let star = (0..8).map(|point| {
                        let far = if point % 2 == 0 { 3.4 + level * 3.6 } else { 1.5 + level };
                        let (sin, cos) = (point as f32 * TAU / 8.).sin_cos();
                        [x + wide / 2. + sin * far, middle - cos * far * open]
                    });
                    pen.shape(&star.collect::<Vec<_>>(), letter);
                } else {
                    pen.word(sign.encode_utf8(&mut [0; 4]), [x + wide / 2., middle], 20., letter);
                }
            }
            if open < 1. {
                pen.rect(area, 0., BLACK.clear(0.45 * (1. - open)));
            }
        });
    }
}

impl Visual for Departures {
    fn step(&mut self, sound: &Sound, stage: &Stage) {
        let is_colored = stage.variant == COLORED;
        let rows = rows_of(stage.variant);
        let columns = ((stage.width / if is_colored { 13. } else { 16.5 }) as usize).max(6);
        if self.key != (columns, stage.variant) {
            self.key = (columns, stage.variant);
            self.random = Random::new(41);
            let random = &mut self.random;
            let flap = |_| Flap { turned: 1., old: ' ', new: ' ', turns: 0, level: 0., taste: random.next() };
            self.flaps = (0..columns * rows).map(flap).collect();
        }
        let words: Vec<char> = stage.words.to_uppercase().chars().take(columns).collect();
        let left = columns.saturating_sub(words.len()) / 2;
        let time = stage.choose(0.13, 0.34);
        for (place, flap) in self.flaps.iter_mut().enumerate() {
            let (column, row) = (place % columns, place / columns);
            let level = sound.band((column as f32 + 0.5) / columns as f32 * 0.96);
            let rise = level - flap.level;
            flap.level = near(flap.level, level, stage.passed, 0.12);
            flap.turned += stage.passed / time;
            if is_colored {
                let edge = 0.1 + flap.taste * 0.62 + (2 - row) as f32 * 0.05;
                let color = ['1', '2', '3'][(flap.taste * 2.99) as usize];
                let wanted = if level > edge + 0.06 {
                    color
                } else if level < edge - 0.03 {
                    ' '
                } else {
                    flap.new
                };
                if flap.turned >= 1. && wanted != flap.new {
                    (flap.old, flap.new, flap.turned) = (flap.new, wanted, 0.);
                }
                continue;
            }
            let empty = if stage.variant == STARRY { STAR } else { ' ' };
            let known = column.checked_sub(left).and_then(|at| words.get(at)).copied();
            let own = known.filter(|sign| !sign.is_whitespace()).unwrap_or(empty);
            if own != ' ' && rise > stage.choose(0.15, 0.3) && flap.turns == 0 && level > 0.3 {
                flap.turns = if stage.is_calm { 1 } else { 2 + (self.random.next() * 3.) as u32 };
            }
            if flap.turned < 1. {
                continue;
            }
            if flap.turns > 0 {
                flap.turns -= 1;
                let any = (self.random.next() * LETTERS.len() as f32) as usize % LETTERS.len();
                flap.old = flap.new;
                flap.new = if flap.turns > 0 { char::from(LETTERS[any]) } else { own };
                flap.turned = 0.;
            } else if flap.new != own {
                (flap.old, flap.new, flap.turned) = (flap.new, own, 0.);
            }
        }
    }

    fn paint(&self, _: &Sound, stage: &Stage, tones: &Tones, pen: &mut Pen) {
        let rows = rows_of(self.key.1);
        let columns = (self.flaps.len() / rows).max(1);
        let each = stage.width / columns as f32;
        let tall = if rows > 1 { 13.4 } else { 33. };
        let top = (stage.height - rows as f32 * (tall + 1.4) + 1.4) / 2.;
        for (place, flap) in self.flaps.iter().enumerate() {
            let (column, row) = (place % columns, place / columns);
            let card = Card {
                x: column as f32 * each + 1.,
                y: top + row as f32 * (tall + 1.4),
                wide: each - 2.,
                tall,
                level: flap.level,
                ink: tones.at(part_of(column, columns)),
            };
            card.half(flap.new, true, 1., tones, pen);
            if flap.turned >= 1. {
                card.half(flap.new, false, 1., tones, pen);
            } else {
                card.half(flap.old, false, 1., tones, pen);
                let open = (flap.turned * PI).cos();
                if open > 0. {
                    card.half(flap.old, true, open, tones, pen);
                } else {
                    card.half(flap.new, false, -open, tones, pen);
                }
            }
            if rows == 1 {
                let pin = tones.0[1].dark(0.45);
                let y = card.y + tall / 2. - 2.4;
                for x in [card.x - 0.6, card.x + card.wide - 0.6] {
                    pen.rect([x, y, 1.2, 4.8], 0., pin);
                }
            }
        }
    }
}
