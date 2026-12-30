use super::flow::{Flow, NIGHT, between, ease, ease_all};
use crate::taskbar::visuals::kit::unit;
use crate::taskbar::visuals::shape::Shape;
use crate::taskbar::visuals::{Paint, Pen, Stage, Tones, Visual};
use std::f32::consts::{PI, TAU};
use yncorkit_audio::Sound;

const SAILING: u32 = 0;
const LIGHTHOUSE: u32 = 1;
const WOOD: u32 = 0x462828;
const LENGTHS: [f32; 3] = [58., 74., 96.];
const BOAT: f32 = 0.68;

pub struct Ocean {
    flow: Flow,
    levels: Vec<f32>,
    ways: [f32; 3],
    boat: Option<[f32; 2]>,
}

struct Crest {
    at: [f32; 2],
    size: f32,
    number: f32,
}

impl Default for Ocean {
    fn default() -> Self {
        Self { flow: Flow::default(), levels: Vec::new(), ways: [0., 2., 4.], boat: None }
    }
}

impl Crest {
    fn spot(&self, along: f32, down: f32) -> [f32; 2] {
        [self.at[0] + along * self.size, self.at[1] + down * self.size]
    }
}

impl Ocean {
    fn wave(&self, row: usize, at: f32, stage: &Stage) -> [f32; 3] {
        let turn = TAU / LENGTHS[row];
        let level = between(&self.levels, [0.85, 0.5, 0.12][row] * 0.6 + unit(at / stage.width) * 0.4);
        let tall = [4.6, 7., 8.5][row] * (0.32 + 1.35 * level);
        let (sin, cos) = (at * turn - self.ways[row] * 1.6).sin_cos();
        let sharp = (0.7 / (turn * tall)).min(1.);
        let x = at - tall * sharp * sin + tall * 0.35 * cos.max(0.).powi(3);
        [x, stage.height * [0.46, 0.62, 0.82][row] - tall * cos, tall]
    }

    fn surface(&self, row: usize, x: f32, stage: &Stage) -> [f32; 2] {
        let mut at = x;
        for _ in 0..4 {
            at += (x - self.wave(row, at, stage)[0]) * 0.7;
        }
        let [before, after] = [at - 5., at + 5.].map(|at| self.wave(row, at, stage));
        let slope = (after[1] - before[1]).atan2((after[0] - before[0]).max(4.));
        [self.wave(row, at, stage)[1], slope.clamp(-0.5, 0.5)]
    }

    fn lighthouse(&self, sound: &Sound, stage: &Stage, tones: &Tones, pen: &mut Pen) {
        let (x, y) = (stage.width * 0.8, 11.);
        let cos = (self.flow.time * 1.9).cos();
        let side = if cos > 0. { 1. } else { -1. };
        let long = (stage.width * 0.5).min(150.) * cos.abs();
        let [light, warm, deep] = tones.0;
        let seen = 0.12 + 0.4 * cos.abs() * (0.4 + 0.6 * sound.power);
        let beam = Paint::across(x, x + side * long.max(8.), light.clear(seen), light.clear(0.));
        let far = x + side * long;
        pen.shape(&[[x, y - 1.5], [far, y - 9.], [far, y + 9.], [x, y + 1.5]], beam);
        pen.shape(&[[x - 3., 14.], [x + 3., 14.], [x + 4.6, 36.], [x - 4.6, 36.]], light.light(0.5));
        pen.shape(&[[x - 3.6, 20.], [x + 3.6, 20.], [x + 4., 26.], [x - 4., 26.]], warm);
        pen.rect([x - 4.4, 13., 8.8, 2.], 1., warm);
        pen.shape(&[[x - 3.4, 8.], [x, 4.], [x + 3.4, 8.]], warm);
        pen.rect([x - 2.3, 8., 4.6, 5.], 0., light.light(0.7));
        pen.oval([x, 38.], [15., 6.], 0., deep.toward(NIGHT, 0.78));
    }

    fn sailboat(&self, stage: &Stage, tones: &Tones, pen: &mut Pen) {
        let Some([y, turn]) = self.boat else {
            return;
        };
        pen.moved([stage.width * BOAT, y - 1.], turn, [1., 1.], |pen| {
            let mut sail = Shape::default();
            sail.go(1., -3.).line(1.6, -24.).bend([9., -13.], [12., -4.]).close();
            pen.fill(&sail, tones.0[0].light(0.55));
            let mut sail = Shape::default();
            sail.go(-0.6, -3.).line(0.2, -21.).bend([-8., -11.], [-9., -4.]).close();
            pen.fill(&sail, tones.0[1]);
            let mut hull = Shape::default();
            hull.go(-13., -2.5)
                .line(14., -2.5)
                .bend([10., 4.], [5., 4.])
                .line(-7., 4.)
                .bend([-11., 3.], [-13., -2.5])
                .close();
            pen.fill(&hull, tones.0[0].toward(WOOD, 0.35));
        });
    }

    fn crests(&self, row: usize, stage: &Stage) -> Vec<Crest> {
        let long = LENGTHS[row];
        let way = self.ways[row] * 1.6 / TAU * long;
        let first = ((-60. - way) / long).floor() as i32;
        let last = ((stage.width + 60. - way) / long).ceil() as i32;
        let crest = |place: i32| {
            let [x, y, tall] = self.wave(row, place as f32 * long + way, stage);
            Crest { at: [x, y], size: tall * [0.62, 0.9, 0.95][row], number: place as f32 }
        };
        (first..last).map(crest).collect()
    }
}

impl Visual for Ocean {
    fn step(&mut self, sound: &Sound, stage: &Stage) {
        let passed = self.flow.step(sound, stage, 0.5);
        ease_all(&mut self.levels, 12, sound, stage, [0.16, 0.7]);
        for (way, speed) in self.ways.iter_mut().zip([0.8, 1.15, 1.6]) {
            *way += passed * speed * (1. + sound.power * 0.9);
        }
        self.boat = (stage.variant == SAILING).then(|| {
            let [y, turn] = self.surface(1, stage.width * BOAT, stage);
            let [old_y, old_turn] = self.boat.unwrap_or([y, 0.]);
            [ease(old_y, y, stage, [0.09; 2]), ease(old_turn, turn, stage, [0.16; 2])]
        });
    }

    fn paint(&self, sound: &Sound, stage: &Stage, tones: &Tones, pen: &mut Pen) {
        let (width, height, [light, warm, deep]) = (stage.width, stage.height, tones.0);
        let inks = [deep.toward(NIGHT, 0.5), deep.mix(warm, 0.25), warm.mix(deep, 0.25)];
        for (row, ink) in inks.into_iter().enumerate() {
            if row == 1 && stage.variant == LIGHTHOUSE {
                self.lighthouse(sound, stage, tones, pen);
            }
            if row == 2 {
                self.sailboat(stage, tones, pen);
            }
            let (mut sea, step) = (Shape::default(), (width / 300.).max(3.));
            sea.go(-60., height + 2.);
            for place in 0..=((width + 80.) / step) as usize {
                let [x, y, _] = self.wave(row, place as f32 * step - 40., stage);
                sea.line(x, y);
            }
            sea.line(width + 60., height + 2.).close();
            let paint = Paint::down(height * [0.3, 0.42, 0.6][row], height, ink, ink.toward(NIGHT, 0.62));
            pen.fill(&sea, paint);
            let crests = self.crests(row, stage);
            let (mut curls, mut foam) = (Shape::default(), Shape::default());
            for crest in &crests {
                curl(&mut curls, crest);
                froth(&mut foam, crest);
            }
            pen.fill(&curls, paint);
            let white = light.light(if row == 0 { 0.1 } else { 0.5 });
            pen.fill(&foam, white.clear([0.38, 0.88, 1.][row]));
            let spray = unit(sound.treble * 1.8 + sound.beat * 0.5);
            if row == 0 || spray <= 0.1 {
                continue;
            }
            for crest in &crests {
                for drop in 0..4 {
                    let drop = drop as f32;
                    let way = self.flow.time * (1.6 + drop * 0.3) + drop * 0.29 + crest.number * 0.37;
                    let way = way.rem_euclid(1.);
                    let along = 1.1 + way * (1.1 + drop * 0.35);
                    let [x, y] = crest.spot(along, -0.5 - (way * PI).sin() * (0.5 + drop * 0.22));
                    pen.dot(x, y, 1.5 - 0.5 * way, white.clear((1. - way) * (spray * 1.6).min(1.)));
                }
            }
        }
    }
}

fn curl(shape: &mut Shape, crest: &Crest) {
    let at = |along: f32, down: f32| crest.spot(along, down);
    let [x, y] = at(-2., 0.75);
    let [end_x, end_y] = at(-1.2, 1.7);
    shape
        .go(x, y)
        .curve(at(-1., -0.1), at(-0.3, -0.62), at(0.75, -0.5))
        .curve(at(1.5, -0.4), at(1.95, 0.1), at(1.8, 0.82))
        .curve(at(1.45, 0.2), at(0.95, 0.1), at(0.8, 0.55))
        .bend(at(0.7, 1.), at(1.1, 1.5))
        .line(end_x, end_y)
        .close();
}

fn froth(shape: &mut Shape, crest: &Crest) {
    let at = |along: f32, down: f32| crest.spot(along, down);
    let [x, y] = at(-1.35, 0.3);
    shape
        .go(x, y)
        .curve(at(-0.8, -0.2), at(-0.3, -0.66), at(0.75, -0.54))
        .curve(at(1.55, -0.44), at(2.02, 0.1), at(1.8, 0.9))
        .curve(at(1.62, 0.42), at(1.4, 0.2), at(1.12, 0.22))
        .curve(at(1.1, -0.02), at(0.75, -0.1), at(0.5, 0.08))
        .curve(at(0.3, -0.2), at(-0.1, -0.2), at(-0.3, 0.08))
        .bend(at(-0.8, -0.02), [x, y])
        .close();
}
