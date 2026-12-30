use super::flow::{Flow, Layout, NIGHT, ease};
use crate::taskbar::visuals::kit::unit;
use crate::taskbar::visuals::random::Random;
use crate::taskbar::visuals::shape::Shape;
use crate::taskbar::visuals::{Ink, Paint, Pen, Stage, Tones, Visual};
use yncorkit_audio::Sound;

const WALL: u32 = 0;
const CAMP: u32 = 1;
const CANDLES: u32 = 2;
const WOOD: u32 = 0x221818;
const WICK: u32 = 0x1b1517;
const MOST_SPARKS: usize = 70;

#[derive(Default)]
pub struct Fire {
    flow: Flow,
    layout: Layout,
    random: Random,
    flames: Vec<Flame>,
    camps: Vec<f32>,
    sparks: Vec<Spark>,
}

struct Flame {
    x: f32,
    lift: f32,
    part: f32,
    wide: f32,
    tall: f32,
    turn: f32,
    level: f32,
}

struct Spark {
    x: f32,
    y: f32,
    speed: f32,
    turn: f32,
    age: f32,
    life: f32,
}

impl Fire {
    fn lay_out(&mut self, stage: &Stage) {
        let (width, random) = (stage.width, &mut self.random);
        self.flames.clear();
        self.camps.clear();
        self.sparks.clear();
        let mut add = |x: f32, lift: f32, part: f32, [wide, tall]: [f32; 2], turn: f32| {
            self.flames.push(Flame { x, lift, part: unit(part), wide, tall, turn, level: 0. });
        };
        match stage.variant {
            CAMP => {
                let count = stage.count(110., 1);
                for place in 0..count {
                    let middle = (place as f32 + 0.5) * width / count as f32;
                    self.camps.push(middle);
                    for side in -3_i8..=3 {
                        let (far, side_part) = (f32::from(side.abs()), f32::from(side));
                        let tall = if side % 2 == 0 { 1.32 } else { 0.95 } - far * 0.19;
                        let part = (place as f32 + 0.5 + side_part * 0.13) / count as f32;
                        add(middle + side_part * 6.5, 5., part, [17. - far * 1.4, tall], random.next() * 9.);
                    }
                }
            }
            CANDLES => {
                let count = ((width / 25.) as usize).max(3);
                for place in 0..count {
                    let lift = 10. + (place * 5 % 7) as f32 / 6. * 13.;
                    let x = (place as f32 + 0.5) * width / count as f32;
                    add(x, lift, place as f32 / (count - 1) as f32, [7.5, 0.42], random.next() * 9.);
                }
            }
            _ => {
                let apart = (width / 140.).max(11.);
                let (mut x, mut is_short) = (apart * 0.2, false);
                while x < width + apart {
                    let tall = if is_short { 0.5 + 0.3 * random.next() } else { 0.95 + 0.25 * random.next() };
                    add(x, 0., x / width, [apart * (1.25 + 0.9 * tall), tall], random.next() * 9.);
                    is_short = !is_short;
                    x += apart * (0.7 + random.next() * 0.6);
                }
            }
        }
    }

    fn flame(&self, shape: &mut Shape, flame: &Flame, layer: usize, stage: &Stage) {
        let (time, is_candle) = (self.flow.time, stage.variant == CANDLES);
        let (x, y, level, turn) = (flame.x, stage.height - flame.lift, flame.level, flame.turn);
        let reach = if is_candle { 0.3 + 0.62 * level } else { flame.tall * (0.2 + 0.95 * level) };
        let flicker = 0.82 + 0.12 * (time * 8. + turn * 3.).sin() + 0.1 * (time * 3.1 + turn * 5.).sin();
        let tall = (y - 2.) * reach * flicker * [1., 0.68, 0.38][layer];
        let wide = flame.wide * [1., 0.66, 0.36][layer] * (0.85 + 0.2 * level);
        let lean = ((time * 4.1 + turn).sin() * 0.6 + (time * 7.3 + turn * 2.).sin() * 0.4) * tall * 0.24;
        let bow = if turn % 2. > 1. { wide * 0.09 } else { wide * -0.09 };
        let neck = |side: f32| [x + side * wide * 0.13 + bow + lean * 0.45, y - tall * 0.58];
        shape
            .go(x - wide / 2., y)
            .curve([x - wide * 0.72, y - tall * 0.36], neck(-1.), [x + lean, y - tall])
            .curve(neck(1.), [x + wide * 0.72, y - tall * 0.34], [x + wide / 2., y]);
        if is_candle {
            shape.bend([x, y + 2.4], [x - wide / 2., y]);
        }
        shape.close();
    }

    fn candles(&self, stage: &Stage, tones: &Tones, pen: &mut Pen) {
        for flame in &self.flames {
            let (x, y, level) = (flame.x, stage.height - flame.lift, flame.level);
            pen.dot(x, y - 7., 8. + 7. * level, tones.0[1].clear(0.05 + 0.12 * level));
            let top = tones.0[0].light(0.35).clear(0.55 + 0.4 * level);
            let wax = Paint::down(y, stage.height, top, tones.0[1].toward(NIGHT, 0.55));
            pen.rect([x - 4.2, y + 1.5, 8.4, flame.lift + 3.], 1.6, wax);
            pen.rect([x - 0.6, y - 1.6, 1.2, 3.4], 0., Ink::from(WICK));
        }
    }
}

impl Visual for Fire {
    fn step(&mut self, sound: &Sound, stage: &Stage) {
        if self.layout.changed(stage) {
            self.lay_out(stage);
        }
        let passed = self.flow.step(sound, stage, 1.);
        for flame in &mut self.flames {
            flame.level = ease(flame.level, sound.band(flame.part), stage, [0.05, 0.22]);
        }
        if sound.hit > 0. && stage.variant < CANDLES && !self.flames.is_empty() {
            for _ in 0..(4. + stage.width / 90.).min(16.) as usize {
                let random = &mut self.random;
                let place = (random.next() * self.flames.len() as f32) as usize % self.flames.len();
                let flame = &self.flames[place];
                self.sparks.push(Spark {
                    x: flame.x + (random.next() - 0.5) * 8.,
                    y: stage.height * (0.75 - 0.4 * flame.level),
                    speed: 20. + random.next() * 34.,
                    turn: random.next() * 9.,
                    age: 0.,
                    life: 0.8 + random.next() * 0.7,
                });
            }
        }
        let rest = self.flow.rest(stage);
        for spark in &mut self.sparks {
            spark.y -= spark.speed * passed;
            spark.x += (spark.y * 0.14 + spark.turn).sin() * passed * 16.;
            spark.age += passed / spark.life + rest;
        }
        self.sparks.retain(|spark| spark.age < 1. && spark.y > -3.);
        let extra = self.sparks.len().saturating_sub(MOST_SPARKS);
        self.sparks.drain(..extra);
    }

    fn paint(&self, sound: &Sound, stage: &Stage, tones: &Tones, pen: &mut Pen) {
        let (height, [light, warm, deep]) = (stage.height, tones.0);
        if stage.variant == CANDLES {
            self.candles(stage, tones, pen);
        } else if stage.variant == WALL {
            let area = [0., height * 0.45, stage.width, height * 0.55];
            pen.fading(area, 0., deep.clear(0.), warm.clear(0.16 + 0.3 * sound.bass));
        }
        let layers = [
            (2., deep.clear(0.55), deep.mix(warm, 0.6).clear(0.95)),
            (8., warm.clear(0.85), warm.mix(light, 0.7).clear(0.95)),
            (20., light.clear(0.95), light.light(0.75)),
        ];
        for (layer, (from, top, bottom)) in layers.into_iter().enumerate() {
            let mut shape = Shape::default();
            for flame in &self.flames {
                self.flame(&mut shape, flame, layer, stage);
            }
            pen.fill(&shape, Paint::down(from, height, top, bottom));
        }
        for middle in &self.camps {
            let ink = deep.toward(WOOD, 0.72);
            for side in [1., -1.] {
                let log = [[middle - 23. * side, height - 2.4], [middle + 19. * side, height - 7.5]];
                pen.trace_round(&Shape::line_of(&log), 4.6, ink);
            }
        }
        for spark in &self.sparks {
            let ink = light.light(0.4).clear((1. - spark.age) * 0.95);
            pen.dot(spark.x, spark.y, 1.35 * (1. - spark.age * 0.5), ink);
        }
    }
}
