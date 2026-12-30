use super::flow::{Flow, Layout, NIGHT, ease};
use crate::taskbar::visuals::kit::unit;
use crate::taskbar::visuals::random::Random;
use crate::taskbar::visuals::shape::Shape;
use crate::taskbar::visuals::{Ink, Paint, Pen, Stage, Tones, Visual};
use std::f32::consts::{PI, TAU};
use yncorkit_audio::Sound;

const CROWD: usize = 1;
const FISH_ONLY: usize = 2;
const JOINTS: usize = 9;
const EYE: u32 = 0x1a141a;
const SHADE: u32 = 0x0a080e;
const APART: [f32; 3] = [50., 32., 46.];
const GIRTH: [f32; JOINTS] = [0.62, 0.92, 1., 0.98, 0.86, 0.66, 0.46, 0.29, 0.17];
const MOST_RINGS: usize = 20;

#[derive(Default)]
pub struct Koi {
    flow: Flow,
    layout: Layout,
    random: Random,
    fish: Vec<Fish>,
    pads: Vec<Pad>,
    rings: Vec<[f32; 4]>,
}

struct Fish {
    x: f32,
    middle: f32,
    way: f32,
    drift: f32,
    swing: f32,
    part: f32,
    tone: f32,
    long: f32,
    level: f32,
}

struct Pad {
    x: f32,
    y: f32,
    size: f32,
    angle: f32,
    part: f32,
    level: f32,
    has_flower: bool,
}

struct Spine {
    joints: [[f32; 3]; JOINTS],
    girth: f32,
}

impl Spine {
    fn side(&self, joint: usize, side: f32) -> [f32; 2] {
        let [x, y, angle] = self.joints[joint];
        let far = GIRTH[joint] * self.girth * side;
        [x - angle.sin() * far, y + angle.cos() * far]
    }
}

impl Fish {
    fn heading(&self) -> f32 {
        let turn = (self.drift.cos() * 5.25).atan2((9. + 50. * self.level) * 0.9) * 0.8;
        if self.way > 0. { turn } else { PI - turn }
    }

    fn spine(&self) -> Spine {
        let (heading, step) = (self.heading(), self.long * 0.76 / (JOINTS - 1) as f32);
        let (mut x, mut y) = (self.x, self.middle + self.drift.sin() * 7.);
        let joints = std::array::from_fn(|joint| {
            let part = joint as f32 / (JOINTS - 1) as f32;
            let swing = (0.08 + 0.62 * part.powf(1.3)) * (0.55 + 0.5 * self.level);
            let angle = heading + swing * (self.swing - part * 3.6).sin();
            let spot = [x, y, angle];
            x -= angle.cos() * step;
            y -= angle.sin() * step;
            spot
        });
        Spine { joints, girth: self.long * 0.125 }
    }

    fn paint(&self, tones: &Tones, pen: &mut Pen) {
        let [light, warm, deep] = tones.0;
        let (spine, heading) = (self.spine(), self.heading());
        let (body, spots) = match self.tone {
            tone if tone < 0.3 => (warm.light(0.12), light.light(0.5)),
            tone if tone < 0.65 => (light.light(0.62), warm),
            _ => (light.light(0.62), deep),
        };
        let mut shade = Shape::default();
        let below = spine.joints.map(|[x, y, _]| [x + 1.5, y + spine.girth * 0.9]);
        let [x, y, _] = spine.joints[4];
        shade.smooth(&below).line(x + 1.5, y + spine.girth * 1.7).close();
        pen.fill(&shade, Ink::from(SHADE).clear(0.35));
        self.fins(&spine, heading, body.clear(0.62), pen);
        let (sin, cos) = heading.sin_cos();
        let [head_x, head_y, _] = spine.joints[0];
        let nose = [head_x + cos * spine.girth * 0.5, head_y + sin * spine.girth * 0.5];
        let mut upper = vec![nose];
        upper.extend((0..JOINTS).map(|joint| spine.side(joint, 1.)));
        let mut lower: Vec<_> = (0..JOINTS).rev().map(|joint| spine.side(joint, -1.)).collect();
        lower.push(nose);
        pen.ribbon(&upper, &lower, body, body);
        let patches: &[(usize, usize, f32)] =
            if self.tone < 0.65 { &[(1, 3, 0.82), (5, 7, 0.86)] } else { &[(2, 5, 0.84)] };
        for &(from, to, wide) in patches {
            let upper: Vec<_> = (from..=to)
                .map(|joint| spine.side(joint, wide * if joint == from || joint == to { 0.45 } else { 1. }))
                .collect();
            let narrow = |joint: usize| match joint {
                joint if joint == from => 0.3,
                joint if joint == to => 0.6,
                _ => 0.9,
            };
            let lower: Vec<_> =
                (from..=to).rev().map(|joint| spine.side(joint, -wide * narrow(joint))).collect();
            pen.ribbon(&upper, &lower, spots.clear(0.95), spots.clear(0.95));
        }
        for side in [0.62, -0.62] {
            let [x, y] = spine.side(1, side);
            pen.dot(x, y, 0.8, Ink::from(EYE));
        }
    }

    fn fins(&self, spine: &Spine, heading: f32, ink: Ink, pen: &mut Pen) {
        let [x, y, angle] = spine.joints[JOINTS - 1];
        let tail = [x + angle.cos() * 2., y + angle.sin() * 2.];
        for side in [1., -1.] {
            let mut shape = Shape::default();
            let flick = side * 0.42 + 0.35 * (self.swing - 4.4).sin();
            shape.leaf(tail, self.long * 0.31, angle + PI + flick, 0.3);
            pen.fill(&shape, ink);
            let mut shape = Shape::default();
            let row = side * (0.95 + 0.3 * (self.swing * 0.8 + side).sin());
            shape.leaf(spine.side(2, side * 0.8), self.long * 0.2, heading + PI - row, 0.42);
            pen.fill(&shape, ink);
            let mut shape = Shape::default();
            shape.leaf(spine.side(5, side * 0.7), self.long * 0.11, heading + PI - side * 0.8, 0.4);
            pen.fill(&shape, ink);
        }
    }
}

impl Pad {
    fn paint(&self, time: f32, tones: &Tones, pen: &mut Pen) {
        let [light, warm, deep] = tones.0;
        let (x, y, size) = (self.x, self.y, self.size * (1. + 0.14 * self.level));
        let angle = self.angle + (time * 0.5 + self.angle).sin() * 0.15;
        let ink = deep.toward(NIGHT, 0.38 - 0.2 * self.level);
        pen.dot(x + 1.5, y + 2., size, Ink::from(SHADE).clear(0.3));
        let mut shape = Shape::default();
        shape.go(x, y).arc([x, y], [size, size], 0., [angle + 0.24, angle + TAU - 0.24]).close();
        let (from, to) = ([x - size, y - size], [x + size, y + size]);
        pen.fill(&shape, Paint::Fade { from, to, first: ink.mix(warm, 0.28), last: ink });
        let mut veins = Shape::default();
        for vein in 1..7 {
            let (sin, cos) = (angle + vein as f32 * TAU / 7.).sin_cos();
            veins.go(x + cos * 1.5, y + sin * 1.5).line(x + cos * size * 0.8, y + sin * size * 0.8);
        }
        pen.trace(&veins, 1., ink.light(0.25).clear(0.5));
        if !self.has_flower {
            return;
        }
        let bloom = 3.4 + 3.4 * self.level;
        for (petals, grow, white) in [(7, 1., 0.25), (5, 0.66, 0.7)] {
            let mut shape = Shape::default();
            for petal in 0..petals {
                let turn = angle + petal as f32 * TAU / petals as f32;
                shape.leaf([x, y], bloom * grow * 1.25, turn, 0.34);
            }
            pen.fill(&shape, warm.light(white));
        }
        pen.dot(x, y, 1.3, light);
    }
}

impl Koi {
    fn lay_out(&mut self, stage: &Stage) {
        let (width, height, random) = (stage.width, stage.height, &mut self.random);
        let variant = stage.variant as usize % 3;
        let count = stage.count(APART[variant], 2).min(40);
        let fish = |place: usize| Fish {
            x: (place as f32 + random.next() * 0.7) * width / count as f32,
            middle: height * (0.3 + 0.4 * (place * 3 % 5) as f32 / 4.),
            way: if place % 3 == 1 { -1. } else { 1. },
            drift: random.next() * 9.,
            swing: random.next() * 9.,
            part: place as f32 / count as f32,
            tone: random.next(),
            long: if variant == CROWD { 27. } else { 34. } * (0.88 + 0.24 * random.next()),
            level: 0.,
        };
        self.fish = (0..count).map(fish).collect();
        let count = if variant == FISH_ONLY { 0 } else { ((width / 92.) as usize).max(2) };
        let pad = |place: usize| Pad {
            x: (place as f32 + 0.3 + random.next() * 0.4) * width / count as f32,
            y: if random.next() < 0.5 { 6. + random.next() * 4. } else { height - 6. - random.next() * 4. },
            size: 8. + random.next() * 3.5,
            angle: random.next() * 6.,
            part: random.next(),
            level: 0.,
            has_flower: place.is_multiple_of(2),
        };
        self.pads = (0..count).map(pad).collect();
        self.rings.clear();
    }
}

impl Visual for Koi {
    fn step(&mut self, sound: &Sound, stage: &Stage) {
        if self.layout.changed(stage) {
            self.lay_out(stage);
        }
        let (passed, width) = (self.flow.step(sound, stage, 1.), stage.width);
        for fish in &mut self.fish {
            fish.level = ease(fish.level, sound.band(fish.part), stage, [0.09, 0.5]);
            fish.x += fish.way * passed * (9. + 50. * fish.level);
            fish.swing += passed * (3.4 + 11. * fish.level);
            fish.drift += passed * (0.5 + 0.9 * fish.level);
            if fish.x > width + fish.long + 6. {
                fish.x = -fish.long * 0.4;
            }
            if fish.x < -fish.long - 6. {
                fish.x = width + fish.long * 0.4;
            }
        }
        for pad in &mut self.pads {
            pad.level = ease(pad.level, sound.band(pad.part), stage, [0.08, 0.5]);
        }
        if sound.hit > 0. {
            for _ in 0..(width / 420.).ceil() as usize {
                let (x, y) = (self.random.next() * width, stage.height * (0.2 + 0.6 * self.random.next()));
                self.rings.push([x, y, 0., unit(sound.hit * stage.choose(1., 1.6))]);
            }
        }
        for ring in &mut self.rings {
            ring[2] += stage.passed / stage.choose(1.15, 2.);
        }
        self.rings.retain(|ring| ring[2] < 1.);
        let extra = self.rings.len().saturating_sub(MOST_RINGS);
        self.rings.drain(..extra);
    }

    fn paint(&self, _: &Sound, _: &Stage, tones: &Tones, pen: &mut Pen) {
        for fish in &self.fish {
            fish.paint(tones, pen);
        }
        for [x, y, age, strength] in &self.rings {
            for (late, seen) in [(0., 0.75), (0.18, 0.4)] {
                let wide = age - late;
                if wide > 0. {
                    let mut shape = Shape::default();
                    shape.oval([*x, *y], [wide * 38., wide * 25.], 0.);
                    pen.trace(&shape, 1.4, tones.0[0].clear((1. - age) * strength * seen));
                }
            }
        }
        for pad in &self.pads {
            pad.paint(self.flow.time, tones, pen);
        }
    }
}
