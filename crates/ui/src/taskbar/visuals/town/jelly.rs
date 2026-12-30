use crate::taskbar::visuals::kit::{life, near, part_of, unit};
use crate::taskbar::visuals::random::Random;
use crate::taskbar::visuals::{BLACK, Ink, Pen, Stage, Tones, Visual, WHITE};
use yncorkit_audio::Sound;

const CELL: f32 = 2.;
const EYES: u32 = 0x1c181d;
const EARED: u32 = 1;
const SPROUTING: u32 = 2;

#[derive(Default)]
pub struct Jelly {
    width: f32,
    singers: Vec<Singer>,
}

#[derive(Default)]
struct Singer {
    x: f32,
    size: f32,
    height: f32,
    speed: f32,
    stretch: f32,
    squash: f32,
    slow_level: f32,
    level: f32,
    blink: f32,
    taste: f32,
    rest: f32,
}

impl Jelly {
    fn gather(&mut self, width: f32) {
        let mut random = Random::new(37);
        self.width = width;
        self.singers.clear();
        let mut x = 3.;
        while x < width - 14. {
            let part = x / width;
            let size = if part < 0.34 { 14. } else if part < 0.68 { 11. } else { 9. };
            if x + size * 2. > width {
                break;
            }
            let (blink, taste) = (random.next() * 4., random.next());
            self.singers.push(Singer { x, size, blink, taste, ..Singer::default() });
            x += size * 2. + 6.;
        }
        let shift = (width - x + 6.) / 2.;
        self.singers.iter_mut().for_each(|singer| singer.x += shift);
    }
}

impl Singer {
    fn step(&mut self, level: f32, sound: &Sound, stage: &Stage) {
        let passed = stage.passed;
        let rise = level - self.slow_level;
        self.rest -= passed;
        self.slow_level = near(self.slow_level, level, passed, 0.1);
        self.level = near(self.level, level, passed, stage.choose(0.05, 0.3));
        if self.height <= 0. && self.rest <= 0. && rise > stage.choose(0.12, 0.2) && level > 0.3 {
            self.rest = stage.choose(0.8, 1.3);
            self.speed = stage.choose(52. + level * 42., 38. + level * 14.);
            self.height = 0.01;
        }
        if self.height > 0. {
            self.speed -= 300. * passed;
            self.height += self.speed * passed;
            if self.height <= 0. {
                self.height = 0.;
                self.squash = -(self.speed.abs() * 0.09).min(8.);
            }
        }
        let stretch = if self.height > 0. {
            unit(self.speed.abs() / 90.) * 0.22
        } else {
            -0.2 * unit(-self.squash / 7.)
        };
        self.stretch = near(self.stretch, stretch, passed, 0.04);
        self.squash = near(self.squash, 0., passed, 0.09);
        self.blink -= passed * (0.15 + life(sound));
        if self.blink < -0.14 {
            self.blink = 1.6 + self.taste * 3. + sound.time.sin() * 0.6;
        }
    }

    fn body(&self, middle: f32, foot: f32, ink: Ink, pen: &mut Pen) -> (f32, f32, usize) {
        let rows = (self.size * 0.72 + self.level * 2.6) * (1. + self.stretch);
        let rows = (rows.round() as usize).max(4);
        let half = self.size / 2. * (1. - self.stretch * 0.7);
        let top = foot - rows as f32 * CELL;
        for row in 0..rows {
            let part = (row as f32 + 0.5) / rows as f32;
            let curve = 1. - (1. - (part * 1.28).min(1.)).powi(2);
            let is_last = row == rows - 1;
            let mut wide = (half * (curve.sqrt() * 1.02).min(1.) - if is_last { 1. } else { 0. }).round();
            if self.size > 12. && row as f32 > rows as f32 * 0.6 && !is_last {
                wide += 1.;
            }
            let shade = match row {
                0 | 1 => ink.light(0.25),
                _ if row + 2 >= rows => ink.dark(0.3),
                _ => ink,
            };
            pen.tile([middle - wide * CELL, top + row as f32 * CELL, wide * 2. * CELL, CELL], shade);
        }
        (top, half, rows)
    }

    fn face(&self, middle: f32, top: f32, half: f32, rows: usize, tones: &Tones, ink: Ink, pen: &mut Pen) {
        let is_big = self.size > 9.;
        let eyes = top + (rows as f32 * if is_big { 0.38 } else { 0.3 }).round() * CELL;
        let apart = (half * 0.42).round().max(1.) * CELL;
        let dark = Ink::from(EYES);
        for x in [middle - apart - 1., middle + apart - 1.] {
            if self.blink < 0. {
                pen.tile([x - 1., eyes + 2., 4., 1.4], dark);
            } else {
                pen.tile([x, eyes, 2., 4.], dark);
                pen.tile([x, eyes, 2., 1.6], WHITE);
            }
        }
        let open = (unit(self.level * 1.3) * 2.6).round();
        let mouth = if is_big { 3. } else { 2. };
        let shade = if open > 0. { tones.0[2].dark(0.86) } else { ink.dark(0.55) };
        pen.tile([middle - mouth, eyes + 4.6, mouth * 2., 1.4 + open * 1.7], shade);
        if open > 1. {
            let tongue = tones.0[1].light(0.2);
            pen.tile([middle - mouth + 1., eyes + 4.2 + open * 1.7, mouth * 2. - 2., 1.6], tongue);
        }
    }
}

impl Visual for Jelly {
    fn step(&mut self, sound: &Sound, stage: &Stage) {
        if self.width != stage.width {
            self.gather(stage.width);
        }
        let count = self.singers.len() as f32;
        for (place, singer) in self.singers.iter_mut().enumerate() {
            singer.step(sound.band((place as f32 + 0.5) / count * 0.96), sound, stage);
        }
    }

    fn paint(&self, sound: &Sound, stage: &Stage, tones: &Tones, pen: &mut Pen) {
        let floor = stage.height - 4.;
        pen.tile([0., floor, stage.width, 2.], tones.0[2].dark(0.66));
        for place in 0..(stage.width / 8.).ceil() as usize {
            pen.tile([place as f32 * 8. + 2., floor + 2., 4., 2.], tones.0[2].dark(0.8));
        }
        for (place, singer) in self.singers.iter().enumerate() {
            let ink = tones.at(part_of(place, self.singers.len()));
            let skin = ink.dark(0.22).mix(ink, 0.25 + 0.75 * singer.level);
            let middle = singer.x + singer.size;
            let shadow = (singer.size / 2. * 0.8).round() * (1. - unit(singer.height / 40.));
            pen.tile([middle - shadow * 2., floor, shadow * 4., 2.], BLACK.clear(0.3));
            let foot = floor - (singer.height / 2.).round() * 2.;
            let (top, half, rows) = singer.body(middle, foot, skin, pen);
            pen.tile([middle - (half * 0.55).round() * CELL, top + 4., 2., 2.], ink.light(0.65).clear(0.85));
            if stage.variant == EARED {
                for side in [-1., 1.] {
                    let x = middle + side * (half * 0.55).round() * CELL - 2.;
                    pen.tile([x, top - 4., 2., 2.], skin);
                    pen.tile([x - if side > 0. { 2. } else { 0. }, top - 2., 4., 4.], skin);
                }
            } else if stage.variant == SPROUTING {
                let sway = ((sound.time * 4. + place as f32).sin() * singer.level * 1.4).round();
                let leaf = tones.0[0].dark(0.2);
                pen.tile([middle - 1., top - 6., 2., 7.], leaf);
                for side in [-1., 1.] {
                    let y = top - 8. - if side * sway > 0. { 2. } else { 0. };
                    pen.tile([if side < 0. { middle - 5. } else { middle + 1. }, y + 2., 4., 2.], leaf);
                    pen.tile([if side < 0. { middle - 7. } else { middle + 3. }, y, 4., 2.], leaf);
                }
            }
            singer.face(middle, top, half, rows, tones, ink, pen);
        }
    }
}
