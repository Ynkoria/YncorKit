use crate::taskbar::visuals::kit::{life, mix, near, sprite, unit, wrap};
use crate::taskbar::visuals::random::Random;
use crate::taskbar::visuals::{BLACK, Ink, Pen, Stage, Tones, Visual, WHITE};
use std::collections::VecDeque;
use yncorkit_audio::Sound;

const CELL: f32 = 6.;
const HERO_AT: f32 = 0.24;
const EARTH: u32 = 0x281e24;
const EYES: u32 = 0x1c181d;

struct Hero {
    body: &'static [&'static str],
    legs: [[&'static str; 2]; 2],
}

const HEROES: [Hero; 3] = [
    Hero {
        body: &[
            "....aa..", "....bb..", ".cccccc.", "ccccwkwk", "ccccwkwk", "cccccccc", ".cdddd..", ".cccccc.",
        ],
        legs: [[".cc..cc.", ".c....c."], ["..cccc..", "..c.c..."]],
    },
    Hero {
        body: &[
            "...a....", "...b....", "bbbbbbb.", "bccccccb", "bcwkcwkb", "bccccccb", ".bbbbbb.", "bbddddbb",
        ],
        legs: [[".bb..bb.", ".b....b."], ["..bbbb..", "..b.b..."]],
    },
    Hero {
        body: &[
            "......c..c", "c.....cccc", "c.....cwkc", ".c....cccd", ".cccccccc.", "..cccccc..", "..cccccc..",
        ],
        legs: [["..cc..cc..", ".c......c."], ["...cccc...", "...c..c..."]],
    },
];

pub struct Runner {
    random: Random,
    ground: VecDeque<f32>,
    shift: f32,
    way: f32,
    gems: Vec<Gem>,
    sparks: Vec<Spark>,
    feet: f32,
    fall: f32,
    is_down: bool,
    since: usize,
    rest: i32,
    usual: f32,
}

struct Gem {
    x: f32,
    y: f32,
    tone: f32,
}

struct Spark {
    at: [f32; 2],
    speed: [f32; 2],
    glow: f32,
}

impl Default for Runner {
    fn default() -> Self {
        Self {
            random: Random::new(23),
            ground: VecDeque::new(),
            shift: 0.,
            way: 0.,
            gems: Vec::new(),
            sparks: Vec::new(),
            feet: 30.,
            fall: 0.,
            is_down: true,
            since: 0,
            rest: 0,
            usual: 0.4,
        }
    }
}

impl Runner {
    fn lay(&mut self, sound: &Sound) {
        let last = self.ground.back().copied().unwrap_or(2.);
        self.ground.pop_front();
        self.since += 1;
        self.usual = mix(self.usual, sound.loudness, 0.03);
        let wanted = 2.4 + (sound.loudness - self.usual) * 9. + 1.2 * (self.way * 0.017).sin();
        let wanted = wanted.clamp(1., 5.).round();
        let next = if self.since >= 3 && wanted != last {
            self.since = 0;
            last + (wanted - last).clamp(-2., 2.)
        } else {
            last
        };
        self.ground.push_back(next);
        if self.rest <= 0 && sound.treble > 0.16 && self.random.next() < 0.42 {
            let x = (self.ground.len() - 1) as f32 * CELL - self.shift;
            let y = 34. - next * 4. - self.random.next() * 7.;
            self.gems.push(Gem { x, y, tone: self.random.next() });
            self.rest = 3;
        }
        self.rest -= 1;
    }

    fn floor(&self, x: f32) -> f32 {
        let place = ((x + self.shift) / CELL) as usize;
        let of = |place: usize| self.ground.get(place).copied().unwrap_or(2.);
        46. - of(place).max(of(place + 1)) * 4.
    }

    fn jump(&mut self, sound: &Sound, stage: &Stage) {
        let floor = self.floor(stage.width * HERO_AT + 3.);
        self.fall += stage.passed * 440.;
        self.feet += self.fall * stage.passed;
        self.is_down = self.feet >= floor;
        if !self.is_down {
            return;
        }
        self.feet = near(self.feet, floor, stage.passed, 0.02);
        if self.feet - floor < 0.4 {
            self.feet = floor;
        }
        self.fall = 0.;
        if sound.hit > 0. {
            self.fall = -stage.choose(80. + sound.hit * 12., 64.);
            self.feet = floor - 1.;
        }
    }

    fn collect(&mut self, stage: &Stage) {
        let (hero, feet) = (stage.width * HERO_AT, self.feet);
        let sparks = &mut self.sparks;
        self.gems.retain(|gem| {
            let is_taken = (gem.x - hero - 8.).abs() < 11. && (gem.y - feet + 9.).abs() < 14.;
            if is_taken {
                sparks.extend((0..6).map(|spark| {
                    let (sin, cos) = (spark as f32 * 1.05).sin_cos();
                    Spark { at: [gem.x, gem.y], speed: [cos * 34., sin * 34.], glow: 1. }
                }));
            }
            !is_taken && gem.x > -6.
        });
        for spark in sparks.iter_mut() {
            spark.at[0] += spark.speed[0] * stage.passed;
            spark.at[1] += spark.speed[1] * stage.passed;
            spark.glow -= stage.passed * 2.4;
        }
        sparks.retain(|spark| spark.glow > 0.);
    }

    fn scenery(&self, sound: &Sound, stage: &Stage, tones: &Tones, pen: &mut Pen) {
        let (width, height) = (stage.width, stage.height);
        for star in 0..(width / 16.).ceil() as usize {
            let number = star as f32;
            let x = wrap(number * 37.7 - self.way * 0.12, width + 8.) - 4.;
            let level = sound.band(0.55 + wrap(number * 0.137, 0.42));
            let ink = tones.0[0].clear(0.14 + 0.7 * unit(level * 1.3));
            pen.tile([x, 3. + wrap(number * 13.3, 22.), 2., 2.], ink);
        }
        let hill = tones.0[2].dark(0.8);
        let far = self.way * 0.3;
        for place in 0..(width / 12.) as usize + 2 {
            let number = place as f32 + (far / 12.).floor();
            let tall = 14. + 2. * (3. + 2.6 * (number * 0.7).sin() + 1.6 * (number * 1.9).sin()).round();
            pen.tile([place as f32 * 12. - wrap(far, 12.), height - tall, 12., tall], hill);
        }
        let earth = tones.0[2].toward(EARTH, 0.45);
        let first = ((self.way - self.shift) / CELL).round() as i64;
        for (place, level) in self.ground.iter().enumerate() {
            let (x, y) = (place as f32 * CELL - self.shift, 46. - level * 4.);
            let (ink, number) = (tones.at(unit(x / width)), place as i64 + first);
            pen.tile([x, y, CELL, height - y], earth.dark(0.2));
            pen.tile([x, y, CELL, 2.], ink.dark(0.08));
            pen.tile([x + if number % 2 == 0 { 2. } else { 0. }, y + 2., 2., 2.], ink.dark(0.42));
            if number % 5 == 0 && *level > 2. {
                pen.tile([x + 2., y + 6., 2., 2.], earth.dark(0.5));
            }
        }
    }
}

impl Visual for Runner {
    fn step(&mut self, sound: &Sound, stage: &Stage) {
        let cells = (stage.width / CELL).ceil() as usize + 3;
        if self.ground.len() != cells {
            let level = |cell: usize| {
                let place = cell as f32;
                let rises = [(place * 0.31).sin() > 0.4, (place * 0.17 + 2.).sin() > 0.5];
                2. + rises.into_iter().filter(|rises| *rises).count() as f32
            };
            *self = Self { ground: (0..cells).map(level).collect(), ..Self::default() };
        }
        let way = stage.passed * stage.choose(66., 30.) * life(sound);
        self.way += way;
        self.shift += way;
        while self.shift >= CELL {
            self.shift -= CELL;
            self.lay(sound);
        }
        self.gems.iter_mut().for_each(|gem| gem.x -= way);
        self.jump(sound, stage);
        self.collect(stage);
    }

    fn paint(&self, sound: &Sound, stage: &Stage, tones: &Tones, pen: &mut Pen) {
        self.scenery(sound, stage, tones, pen);
        for gem in &self.gems {
            let ink = tones.at(gem.tone * 0.5).light(0.35);
            let y = gem.y + (sound.time * 5. + gem.x * 0.05).sin().round();
            pen.tile([gem.x - 4., y - 4., 10., 10.], tones.0[0].clear(0.18));
            pen.tile([gem.x, y - 2., 2., 6.], ink);
            pen.tile([gem.x - 2., y, 6., 2.], ink);
            pen.tile([gem.x, y, 2., 2.], WHITE);
        }
        let hero = &HEROES[stage.variant as usize % HEROES.len()];
        let pose = if self.is_down { (self.way / 9.) as usize % 2 } else { 1 };
        let x = (stage.width * HERO_AT / 2.).round() * 2.;
        let y = (self.feet / 2.).round() * 2. - 2. * (hero.body.len() + 2) as f32;
        if stage.variant == 0 {
            pen.dot(x + 10., y + 2., 7. + 3. * sound.beat, tones.0[0].clear(0.12 + 0.2 * sound.beat));
        }
        let ink = |kind: u8| match kind {
            b'a' => tones.0[0].light(0.3 + 0.7 * sound.beat),
            b'b' => tones.0[2].light(0.5),
            b'c' => tones.0[1].light(0.12),
            b'd' => tones.0[1].dark(0.35),
            b'w' => WHITE,
            b'k' => Ink::from(EYES),
            _ => BLACK.clear(0.),
        };
        sprite(pen, hero.body, [x, y], 2., ink);
        sprite(pen, &hero.legs[pose], [x, y + 2. * hero.body.len() as f32], 2., ink);
        for spark in &self.sparks {
            pen.tile([spark.at[0], spark.at[1], 2., 2.], tones.0[0].light(0.4).clear(unit(spark.glow)));
        }
    }
}
