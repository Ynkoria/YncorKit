use crate::taskbar::visuals::kit::{life, near, sprite, unit};
use crate::taskbar::visuals::{BLACK, Ink, Paint, Pen, Stage, Tones, Visual, WHITE};
use yncorkit_audio::Sound;

const HORIZON: f32 = 17.;
const STRIPES: usize = 16;
const GRAVEL: u32 = 0x78727c;
const TIRES: u32 = 0x151216;
const FOREST: u32 = 1;
const DESERT: u32 = 2;
const CAR: &[&str] = &[
    "...cccccccc...",
    "..cwwwwwwwwc..",
    ".cwwwwwwwwwwc.",
    "cccccccccccccc",
    "caaccccccccaac",
    "cddddddddddddc",
    ".kkk......kkk.",
];

#[derive(Default)]
pub struct Race {
    speed: f32,
    way: f32,
    bend: f32,
    lean: f32,
}

#[derive(Clone, Copy)]
struct Road {
    middle: f32,
    wide: f32,
    sway: f32,
}

impl Race {
    fn road(&self, width: f32) -> Road {
        Road { middle: width / 2., wide: (width * 0.36).min(190.), sway: self.bend * (width * 0.3).min(170.) }
    }

    fn sky(&self, sound: &Sound, stage: &Stage, tones: &Tones, pen: &mut Pen) {
        let width = stage.width;
        let low = tones.0[1].dark(0.42);
        pen.fading([0., 0., width, HORIZON], 0., tones.0[2].dark(0.8), low);
        let sun = width / 2. - self.bend * width * 0.09;
        let radius = if stage.variant == DESERT { 9. } else { 12. };
        let y = HORIZON - 1.;
        pen.within([0., 0., width, HORIZON], |pen| {
            pen.dot(sun, y, radius + 4. + sound.beat * 2., tones.0[0].clear(0.16 + 0.14 * sound.beat));
            pen.dot(sun, y, radius, tones.0[0].light(0.15));
            for line in 0..3 {
                let line = line as f32;
                pen.rect([sun - radius, HORIZON - 2.4 - line * 3.3, radius * 2., 1.3 - line * 0.3], 0., low);
            }
        });
        let hill = tones.0[2].dark(0.62);
        for place in 0..(width / 6.) as usize + 2 {
            let (x, number) = (place as f32 * 6., place as f32 + (self.bend * 6.).round() + 400.);
            let away = (x - sun).abs() / (width / 2.).min(260.);
            let rise = 2.2 + 1.5 * (number * 0.6).sin() + 1.2 * (number * 1.45).sin();
            let tall = 2. * (unit(away * 1.6 - 0.25) * rise).round();
            if tall > 0. {
                pen.tile([x, HORIZON - tall, 6., tall], hill);
            }
        }
    }

    fn ground(&self, stage: &Stage, road: Road, tones: &Tones, pen: &mut Pen) {
        let tall = (stage.height - HORIZON) / STRIPES as f32;
        for stripe in 0..STRIPES {
            let (y, part) = (HORIZON + stripe as f32 * tall, (stripe as f32 + 0.5) / STRIPES as f32);
            let is_light = (1.5 / (part + 0.09) + self.way * 2.) as i64 % 2 == 1;
            let (middle, half, curb) = (road.at(part), road.half(part), 3. + part * 8.);
            let sand = tones.0[2].dark(if is_light { 0.7 } else { 0.74 });
            pen.tile([0., y, stage.width, tall], sand.clear(0.9 * (1. - part * 0.75)));
            let edge = if is_light { tones.0[0].dark(0.22) } else { tones.0[1].dark(0.18) };
            pen.tile([middle - half - curb, y, (half + curb) * 2., tall], edge);
            let tar = tones.0[2].toward(GRAVEL, 0.72).dark(if is_light { 0.42 } else { 0.47 });
            pen.tile([middle - half, y, half * 2., tall], tar);
            if is_light {
                let line = tones.0[0].light(0.3).clear(0.55);
                pen.tile([middle - 0.5 - part * 1.6, y, 1. + part * 3.2, tall], line);
            }
        }
    }

    fn roadside(&self, sound: &Sound, stage: &Stage, road: Road, tones: &Tones, pen: &mut Pen) {
        let width = stage.width;
        let rows = if width > 420. { 3 } else { 1 };
        for place in (0..9).rev() {
            let far = (place + 1) as f32 - (self.way * 0.9).rem_euclid(1.);
            let part = 1.12 / (far * 0.95 + 0.02) - 0.12;
            if !(0.02..=1.5).contains(&part) {
                continue;
            }
            let y = HORIZON + part * (stage.height - HORIZON);
            let (middle, half, size) = (road.at(unit(part)), road.half(part), 0.16 + part * 0.95);
            for side in [-1., 1.] {
                for row in 0..rows {
                    let row = row as f32;
                    let x = middle + side * (half * (1.32 + row * 0.85) + 6. + row * 20.);
                    if x < -20. || x > width + 20. {
                        continue;
                    }
                    let ink = tones.at(unit(x / width));
                    let level = unit(sound.band(unit(x / width) * 0.95) * 1.25);
                    match stage.variant {
                        FOREST => tree(pen, [x, y], size, level, ink, tones),
                        DESERT => cactus(pen, [x, y], size, level, ink),
                        _ => lamp(pen, [x, y], size * side, level, ink, tones),
                    }
                }
            }
        }
    }
}

impl Road {
    fn at(&self, part: f32) -> f32 {
        self.middle + self.sway * (1. - part).powi(2)
    }

    fn half(&self, part: f32) -> f32 {
        6. + part.max(0.).powf(1.15) * self.wide
    }
}

fn lamp(pen: &mut Pen, [x, y]: [f32; 2], turned: f32, level: f32, ink: Ink, tones: &Tones) {
    let (size, side) = (turned.abs(), turned.signum());
    let (tall, iron) = (33. * size, tones.0[1].dark(0.35));
    pen.rect([x - 0.8 * size, y - tall, 1.7 * size, tall], 0., iron);
    pen.rect([if side < 0. { x } else { x - 7. * size }, y - tall, 7. * size, 1.5 * size], 0., iron);
    let bulb = [x - side * 7. * size, y - tall + 1.5 * size];
    pen.dot(bulb[0], bulb[1], (3. + 6. * level) * size, ink.clear(0.26 * level));
    pen.dot(bulb[0], bulb[1], 2.4 * size, ink.dark(0.4).mix(ink.light(0.55), level));
}

fn tree(pen: &mut Pen, [x, y]: [f32; 2], size: f32, level: f32, ink: Ink, tones: &Tones) {
    let tall = (20. + 14. * level) * size;
    pen.rect([x - 1.3 * size, y - 6. * size, 2.6 * size, 6. * size], 0., tones.0[1].dark(0.62));
    for layer in 0..3 {
        let layer = layer as f32;
        let (half, foot) = ((10. - layer * 2.4) * size, y - 5. * size - layer * tall * 0.27);
        let leaf = ink.dark(0.58 - layer * 0.1).mix(ink, level * 0.8);
        pen.shape(&[[x - half, foot], [x, foot - tall * 0.42], [x + half, foot]], leaf);
    }
}

fn cactus(pen: &mut Pen, [x, y]: [f32; 2], size: f32, level: f32, ink: Ink) {
    let tall = (17. + 9. * level) * size;
    let skin = ink.dark(0.5).mix(ink, 0.15 + 0.8 * level);
    let (low, high, grown) = (y - tall * 0.42, y - tall * 0.58, 3. * level * size);
    pen.rect([x - 2.4 * size, y - tall, 4.8 * size, tall], 2.4 * size, skin);
    pen.rect([x - 8. * size, low - 2. * size, 8. * size, 3.4 * size], 1.6 * size, skin);
    pen.rect([x - 8. * size, low - 9. * size - grown, 3.4 * size, 10. * size + grown], 1.6 * size, skin);
    pen.rect([x, high - 2. * size, 7.4 * size, 3.4 * size], 1.6 * size, skin);
    pen.rect([x + 4.4 * size, high - 7. * size - grown, 3.4 * size, 8. * size + grown], 1.6 * size, skin);
}

impl Visual for Race {
    fn step(&mut self, sound: &Sound, stage: &Stage) {
        let life = life(sound);
        let push = stage.choose(sound.beat * life * 0.9, 0.);
        let wanted = life * stage.choose(2., 0.9) * (0.6 + sound.power) + push;
        self.speed = near(self.speed, wanted, stage.passed, 0.12);
        self.way = (self.way + stage.passed * self.speed) % 20_000.;
        let bend = (self.way * 0.21).sin() * (0.4 + sound.middle * 1.8).min(1.);
        self.bend = near(self.bend, bend, stage.passed, 0.7);
        self.lean = near(self.lean, -self.bend * 0.32, stage.passed, 0.25);
    }

    fn paint(&self, sound: &Sound, stage: &Stage, tones: &Tones, pen: &mut Pen) {
        let road = self.road(stage.width);
        self.sky(sound, stage, tones, pen);
        self.ground(stage, road, tones, pen);
        self.roadside(sound, stage, road, tones, pen);
        let x = stage.width / 2. + self.lean * road.wide * 0.55 - 14.;
        let y = stage.height - 15.5 - (self.way * 9.).sin().abs() * 0.8 * unit(self.speed);
        pen.rect([x - 1., stage.height - 4., 30., 4.], 2., Paint::Plain(BLACK.clear(0.35)));
        if sound.beat > 0.08 {
            for away in [7., 19.] {
                let long = 2. + sound.beat * 4.;
                pen.tile([x + away, y + 13., 2., long], tones.0[0].clear(0.9 * unit(sound.beat * 1.6)));
                pen.tile([x + away, y + 13., 2., long * 0.4], WHITE.clear(0.8));
            }
        }
        sprite(pen, CAR, [x, y], 2., |kind| match kind {
            b'c' => tones.0[1].light(0.12),
            b'w' => tones.0[2].dark(0.6),
            b'a' => tones.0[0].dark(0.2).light(0.25 + 0.75 * sound.beat),
            b'd' => tones.0[1].dark(0.4),
            b'k' => Ink::from(TIRES),
            _ => BLACK.clear(0.),
        });
    }
}
