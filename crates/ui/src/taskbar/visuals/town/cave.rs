use crate::taskbar::visuals::kit::{life, mix, near, sprite, unit, wrap};
use crate::taskbar::visuals::random::Random;
use crate::taskbar::visuals::shape::Shape;
use crate::taskbar::visuals::{BLACK, Pen, Stage, Tones, Visual, WHITE};
use std::collections::VecDeque;
use yncorkit_audio::Sound;

const CELL: f32 = 4.;
const FLYER_AT: f32 = 0.2;
const SUBMARINE: u32 = 1;
const BAT: u32 = 2;
const MOST_SPARKS: usize = 60;

const SHIP: &[&str] = &[
    "cc..........",
    ".ccc..ww....",
    "addcccwwcc..",
    "aaddccccccbb",
    "addcccccccc.",
    ".ccc........",
    "cc..........",
];
const BOAT: &[&str] = &[
    ".....cc.....",
    ".....c......",
    "a..cccccc...",
    "ddccwcwcwcc.",
    "ddcccccccccb",
    "a..cccccc...",
    "............",
];
const BAT_UP: &[&str] = &[
    "c....cc....c",
    "cc..cccc..cc",
    "cccccwcwcccc",
    ".cccccccccc.",
    "..cc.cc.cc..",
    ".....cc.....",
    "............",
];
const BAT_DOWN: &[&str] = &[
    "............",
    ".....cc.....",
    "....cccc....",
    ".cccwcwccc..",
    "cccccccccccc",
    "cc.c.cc.c.cc",
    "c..........c",
];

pub struct Cave {
    random: Random,
    walls: VecDeque<[f32; 2]>,
    shift: f32,
    way: f32,
    height: f32,
    shots: Vec<Shot>,
    rocks: Vec<Rock>,
    sparks: Vec<Spark>,
    rest: i32,
    last: [f32; 2],
    usual: [f32; 2],
    life: f32,
}

struct Shot {
    x: f32,
    y: f32,
    is_spent: bool,
}

struct Rock {
    x: f32,
    y: f32,
    is_hit: bool,
}

struct Spark {
    at: [f32; 2],
    speed: [f32; 2],
    glow: f32,
}

impl Default for Cave {
    fn default() -> Self {
        Self {
            random: Random::new(29),
            walls: VecDeque::new(),
            shift: 0.,
            way: 0.,
            height: 22.,
            shots: Vec::new(),
            rocks: Vec::new(),
            sparks: Vec::new(),
            rest: 9,
            last: [3., 3.],
            usual: [0.2, 0.4],
            life: 0.,
        }
    }
}

impl Cave {
    fn dig(&mut self, sound: &Sound) {
        self.walls.pop_front();
        self.usual[0] = mix(self.usual[0], sound.treble, 0.03);
        self.usual[1] = mix(self.usual[1], sound.bass, 0.03);
        let above = 5. + (sound.treble - self.usual[0]) * 64. + 2.5 * (self.way * 0.021).sin();
        let below = 7. + (sound.bass - self.usual[1]) * 60. + 3. * (self.way * 0.013 + 1.).sin();
        self.last[0] = mix(self.last[0], above.clamp(2., 19.), 0.4);
        self.last[1] = mix(self.last[1], below.clamp(2., 20.), 0.4);
        let [above, below] = self.last;
        let share = ((above + below - 24.) / (above + below)).max(0.);
        let (above, below) = (above * (1. - share), below * (1. - share));
        self.walls.push_back([above, below]);
        self.rest -= 1;
        if self.rest < 0 {
            self.rest = 13 + (self.random.next() * 14.) as i32;
            let y = mix(above + 4., 44. - below, 0.25 + self.random.next() * 0.5);
            self.rocks.push(Rock { x: (self.walls.len() - 1) as f32 * CELL, y, is_hit: false });
        }
    }

    fn shoot(&mut self, width: f32) {
        for shot in &mut self.shots {
            for rock in &mut self.rocks {
                if rock.is_hit || (shot.x - rock.x).abs() >= 9. || rock.x >= width {
                    continue;
                }
                (rock.is_hit, shot.is_spent) = (true, true);
                for spark in 0..9 {
                    let (sin, cos) = (spark as f32 * 0.7 + self.random.next()).sin_cos();
                    let speed = 16. + self.random.next() * 34.;
                    self.sparks.push(Spark { at: [rock.x, rock.y], speed: [cos * speed, sin * speed], glow: 1. });
                }
            }
        }
    }

    fn flyer(&self, sound: &Sound, stage: &Stage, tones: &Tones, pen: &mut Pen) {
        let light = tones.0[0].light(0.4);
        let x = (stage.width * FLYER_AT / 2.).round() * 2. - 4.;
        let y = (self.height / 2.).round() * 2. - 6.;
        for shot in &self.shots {
            let row = (shot.y / 2.).round() * 2.;
            match stage.variant {
                SUBMARINE => {
                    pen.tile([shot.x - 18., row, 12., 2.], tones.0[0].clear(0.3));
                    pen.tile([shot.x - 6., row - 1., 10., 4.], light);
                    pen.tile([shot.x + 4., row, 2., 2.], light);
                }
                BAT => {
                    for radius in [4., 8., 12.] {
                        let mut ring = Shape::default();
                        ring.arc([shot.x - 6., shot.y], [radius, radius], 0., [-0.75, 0.75]);
                        pen.trace(&ring, 1.6, light.clear(0.9));
                    }
                }
                _ => {
                    pen.tile([shot.x - 12., row - 2., 20., 6.], tones.0[0].clear(0.25));
                    pen.tile([shot.x - 8., row, 14., 2.], light);
                }
            }
        }
        let rows = match stage.variant {
            SUBMARINE => BOAT,
            BAT if self.life > 0.03 && (sound.time * 9.) as usize % 2 == 1 => BAT_DOWN,
            BAT => BAT_UP,
            _ => SHIP,
        };
        if stage.variant == 0 {
            let flicker = ((sound.time * 14.) as usize % 2) as f32 * self.life;
            let long = 4. + 2. * (self.life * (2. + 2. * sound.beat) + flicker).round();
            pen.tile([x - long, y + 6., long, 2.], tones.0[0].clear(0.8));
            for row in [4., 8.] {
                pen.tile([x - long * 0.6, y + row, long * 0.6, 2.], tones.0[1].clear(0.6));
            }
        } else if stage.variant == SUBMARINE {
            for bubble in 0..4 {
                let age = wrap(self.way * 0.03 + bubble as f32 * 0.25, 1.);
                let sway = (age * 9. + bubble as f32).sin() * 2.;
                pen.tile([x - 4. - age * 24., y + 6. - age * 7. + sway, 2., 2.], light.clear(0.7 * (1. - age)));
            }
        }
        sprite(pen, rows, [x, y], 2., |kind| match kind {
            b'a' => tones.0[0],
            b'b' => light,
            b'c' => tones.0[1].light(0.16),
            b'd' => tones.0[1].dark(0.35),
            b'w' => WHITE,
            _ => BLACK.clear(0.),
        });
    }
}

impl Visual for Cave {
    fn step(&mut self, sound: &Sound, stage: &Stage) {
        let cells = (stage.width / CELL).ceil() as usize + 3;
        if self.walls.len() != cells {
            let wall = |cell: usize| [3. + 2. * (cell as f32 * 0.2).sin(), 3. + 2. * (cell as f32 * 0.13).cos()];
            *self = Self { walls: (0..cells).map(wall).collect(), ..Self::default() };
        }
        self.life = life(sound);
        let way = stage.passed * stage.choose(60., 28.) * self.life;
        self.way += way;
        self.shift += way;
        while self.shift >= CELL {
            self.shift -= CELL;
            self.dig(sound);
        }
        let flyer = stage.width * FLYER_AT;
        let ahead = ((flyer + 26. + self.shift) / CELL) as usize;
        let [above, below] = self.walls.get(ahead).copied().unwrap_or([3., 3.]);
        let middle = (above + 48. - below) / 2. + (sound.time * 2.3).sin() * 2. * self.life;
        self.height = near(self.height, middle, stage.passed, stage.choose(0.18, 0.4));
        if sound.hit > 0. {
            self.shots.push(Shot { x: flyer + 22., y: self.height, is_spent: false });
        }
        let speed = stage.passed * stage.choose(210., 90.);
        self.shots.iter_mut().for_each(|shot| shot.x += speed);
        self.rocks.iter_mut().for_each(|rock| rock.x -= way * 1.12);
        self.shoot(stage.width);
        self.shots.retain(|shot| !shot.is_spent && shot.x < stage.width + 9.);
        self.rocks.retain(|rock| !rock.is_hit && rock.x > flyer + 18.);
        for spark in &mut self.sparks {
            spark.at[0] += spark.speed[0] * stage.passed - way * 0.5;
            spark.at[1] += spark.speed[1] * stage.passed;
            spark.glow -= stage.passed * 1.7;
        }
        self.sparks.retain(|spark| spark.glow > 0.);
        let extra = self.sparks.len().saturating_sub(MOST_SPARKS);
        self.sparks.drain(..extra);
    }

    fn paint(&self, sound: &Sound, stage: &Stage, tones: &Tones, pen: &mut Pen) {
        let (width, height) = (stage.width, stage.height);
        for star in 0..(width / 18.).ceil() as usize {
            let number = star as f32;
            let level = unit(sound.band(0.5 + wrap(number * 0.17, 0.45)));
            let x = wrap(number * 41.3 - self.way * 0.25, width + 6.) - 3.;
            pen.tile([x, 8. + wrap(number * 11.7, 30.), 2., 2.], tones.0[0].clear(0.12 + 0.5 * level));
        }
        let stone = tones.0[2].dark(0.52).dark(0.25);
        let first = ((self.way - self.shift) / CELL).round() as i64;
        for (place, [above, below]) in self.walls.iter().enumerate() {
            let x = place as f32 * CELL - self.shift;
            let [above, below] = [above, below].map(|side| (side / 2.).round() * 2.);
            let (ink, number) = (tones.at(unit(x / width)), place as i64 + first);
            pen.tile([x, 0., CELL, above], stone);
            pen.tile([x, height - below, CELL, below], stone);
            pen.tile([x, above, CELL, 2.], ink.dark(0.1));
            pen.tile([x, height - below - 2., CELL, 2.], ink.dark(0.1));
            if number % 3 == 0 {
                pen.tile([x, above - 2., 2., 2.], ink.dark(0.5));
                pen.tile([x + 2., height - below, 2., 2.], ink.dark(0.5));
            }
            if number % 7 == 0 {
                pen.tile([x, above + 2., 2., 2.], ink.dark(0.5));
            }
        }
        let rock = tones.0[1];
        for Rock { x, y, .. } in &self.rocks {
            let y = (y / 2.).round() * 2.;
            pen.tile([x - 4., y - 2., 10., 6.], rock.dark(0.35));
            pen.tile([x - 2., y - 4., 6., 10.], rock.dark(0.35));
            pen.tile([x - 2., y - 2., 4., 2.], rock.light(0.15));
            pen.tile([x + 2., y + 2., 2., 2.], rock.dark(0.62));
        }
        self.flyer(sound, stage, tones, pen);
        for spark in &self.sparks {
            let ink = tones.at(1. - spark.glow).light(0.25).clear(unit(spark.glow * 1.4));
            pen.tile([spark.at[0], spark.at[1], 2., 2.], ink);
        }
    }
}
