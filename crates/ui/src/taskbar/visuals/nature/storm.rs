use super::flow::{Flow, Layout, NIGHT, ease};
use crate::taskbar::visuals::kit::unit;
use crate::taskbar::visuals::random::Random;
use crate::taskbar::visuals::shape::Shape;
use crate::taskbar::visuals::{Paint, Pen, Stage, Tones, Visual};
use yncorkit_audio::Sound;

const DOWNPOUR: u32 = 1;
const INSIDE: u32 = 2;
const MOST_BOLTS: usize = 12;

#[derive(Default)]
pub struct Storm {
    flow: Flow,
    layout: Layout,
    random: Random,
    front: Vec<Cloud>,
    back: Vec<Cloud>,
    rain: Vec<Rain>,
    bolts: Vec<Bolt>,
    turn: usize,
}

struct Cloud {
    x: f32,
    y: f32,
    wide: f32,
    phase: f32,
    part: f32,
    level: f32,
    light: f32,
    puffs: Vec<[f32; 2]>,
}

struct Rain {
    cloud: usize,
    across: f32,
    y: f32,
    speed: f32,
}

struct Bolt {
    way: Vec<[f32; 2]>,
    arms: Vec<Vec<[f32; 2]>>,
    age: f32,
    strength: f32,
}

impl Cloud {
    fn row(count: usize, is_front: bool, stage: &Stage, random: &mut Random) -> Vec<Self> {
        let apart = stage.width / count as f32;
        let (cover, shift, top) = if is_front { (0.98, 0., 21.) } else { (0.8, 0.5, 15.) };
        let lower = match (stage.variant == INSIDE, is_front) {
            (true, true) => 11.,
            (true, false) => 4.,
            _ => 0.,
        };
        let cloud = |place: usize| {
            let wide = apart * cover * (0.85 + 0.3 * random.next());
            let count = (wide / 11.).round().max(4.);
            let puff = |place: usize| {
                let across = (place as f32 + 0.5) / count * 2. - 1.;
                [across * 0.84, (1. - across * across) * (0.75 + 0.35 * random.next()) + 0.28]
            };
            let puffs = (0..count as usize).map(puff).collect();
            Self {
                x: (place as f32 + 0.5 + shift + (random.next() - 0.5) * 0.2) * apart,
                y: top + random.next() * 3. + lower,
                wide,
                phase: random.next() * 9.,
                part: (place as f32 + 0.5) * apart / stage.width,
                level: 0.,
                light: 0.,
                puffs,
            }
        };
        (0..count).map(cloud).collect()
    }

    fn at(&self, time: f32) -> f32 {
        self.x + (time * 0.5 + self.phase).sin() * 4.
    }

    fn shape(&self, x: f32, y: f32, tall: f32, grow: f32) -> Shape {
        let mut shape = Shape::default();
        for [across, up] in &self.puffs {
            let radius = (4.1 + 5.2 * (up - 0.2) * (0.75 + 0.5 * self.level)) * grow;
            shape.dot(x + across * self.wide * 0.46, y - 2.6 - up * tall * 0.62, radius);
        }
        shape
    }

    fn paint(&self, is_front: bool, time: f32, stage: &Stage, tones: &Tones, pen: &mut Pen) {
        let [bright, warm, deep] = tones.0;
        let (x, y, level) = (self.at(time), self.y, self.level);
        let tall = match (is_front, stage.variant == INSIDE) {
            (true, true) => 15.,
            (true, false) => 10.5,
            _ => 8.,
        } * (0.78 + 0.5 * level);
        let light = self.light * if is_front { 1. } else { 0.5 };
        let top = deep.mix(warm, 0.25 * level).mix(bright.light(0.35), 0.12 + 0.12 * level + 0.6 * light);
        let bottom = deep.toward(NIGHT, if is_front { 0.62 } else { 0.74 }).mix(warm, 0.55 * light);
        let mut shape = self.shape(x, y, tall, 1.);
        shape.round([x - self.wide * 0.465, y - 6.4, self.wide * 0.93, 6.4], 3.2);
        let high = top.toward(NIGHT, if is_front { 0.12 } else { 0.45 });
        pen.fill(&shape, Paint::down(y - tall * 1.9, y, high, bottom));
        if is_front {
            let ink = top.light(0.25).clear(0.2 + 0.25 * light);
            pen.fill(&self.shape(x - 1.4, y - 1.8, tall, 0.62), ink);
        }
    }
}

impl Bolt {
    fn new(cloud: &Cloud, strength: f32, height: f32, random: &mut Random) -> Self {
        let mut x = cloud.x + (random.next() - 0.5) * cloud.wide * 0.4;
        let mut y = cloud.y - 2.;
        let (mut way, mut arms) = (vec![[x, y]], Vec::new());
        while y < height - 4. {
            y += 3.5 + random.next() * 4.;
            x += (random.next() - 0.5) * 13.;
            way.push([x, y.min(height - 3.)]);
            if random.next() < 0.45 && y < height - 12. {
                let side = if random.next() < 0.5 { -1. } else { 1. };
                let (mut arm, mut spot) = (vec![[x, y]], [x, y]);
                for _ in 0..(2. + random.next() * 3.).ceil() as usize {
                    spot[0] += side * (3. + random.next() * 5.);
                    spot[1] += 2. + random.next() * 3.;
                    arm.push([spot[0], spot[1].min(height - 3.)]);
                }
                arms.push(arm);
            }
        }
        Self { way, arms, age: 0., strength }
    }
}

impl Storm {
    fn lay_out(&mut self, stage: &Stage) {
        let (count, random) = (stage.count(76., 2), &mut self.random);
        self.front = Cloud::row(count, true, stage, random);
        self.back = Cloud::row(count, false, stage, random);
        self.bolts.clear();
        let drops = stage.width / if stage.variant == DOWNPOUR { 3.2 } else { 6. };
        let drop = |_| Rain {
            cloud: (random.next() * count as f32) as usize % count,
            across: random.next() * 2. - 1.,
            y: random.next() * stage.height,
            speed: 0.8 + random.next() * 0.5,
        };
        self.rain = (0..drops.min(200.) as usize).map(drop).collect();
    }

    fn strike(&mut self, hit: f32, stage: &Stage) {
        let count = self.front.len();
        let strength = unit(hit * stage.choose(1.1, 1.3));
        for _ in 0..count.div_ceil(7) {
            let extra = usize::from(self.random.next() < 0.4);
            self.turn = (self.turn + if count > 3 { 3 } else { 1 } + extra) % count;
            let next = (self.turn + 1) % count;
            let cloud = &mut self.front[self.turn];
            cloud.light = cloud.light.max(strength);
            if stage.variant == INSIDE {
                let beside = &mut self.front[next];
                beside.light = beside.light.max(strength * 0.5);
            } else {
                self.bolts.push(Bolt::new(cloud, strength, stage.height, &mut self.random));
            }
        }
    }
}

impl Visual for Storm {
    fn step(&mut self, sound: &Sound, stage: &Stage) {
        if self.layout.changed(stage) {
            self.lay_out(stage);
        }
        let passed = self.flow.step(sound, stage, 0.6);
        let fade = (-stage.passed / stage.choose(0.2, 0.7)).exp();
        for cloud in self.front.iter_mut().chain(&mut self.back) {
            cloud.level = ease(cloud.level, sound.band(cloud.part * 0.92), stage, [0.07, 0.45]);
            cloud.light *= fade;
        }
        if sound.hit > 0. {
            self.strike(sound.hit, stage);
        }
        for bolt in &mut self.bolts {
            bolt.age += stage.passed / stage.choose(0.42, 1.);
        }
        self.bolts.retain(|bolt| bolt.age < 1.);
        let extra = self.bolts.len().saturating_sub(MOST_BOLTS);
        self.bolts.drain(..extra);
        for drop in &mut self.rain {
            drop.y += drop.speed * passed * 105.;
            if drop.y > stage.height {
                drop.y = 22. - self.random.next() * 5.;
                drop.across = self.random.next() * 2. - 1.;
            }
        }
    }

    fn paint(&self, sound: &Sound, stage: &Stage, tones: &Tones, pen: &mut Pen) {
        let (time, [light, warm, _]) = (self.flow.time, tones.0);
        for cloud in &self.back {
            cloud.paint(false, time, stage, tones, pen);
        }
        if stage.variant != INSIDE {
            let mut shape = Shape::default();
            for drop in &self.rain {
                let cloud = &self.front[drop.cloud];
                if stage.variant != DOWNPOUR && cloud.level < 0.3 {
                    continue;
                }
                let x = cloud.at(time) + drop.across * cloud.wide * 0.42 - (drop.y - 20.) * 0.16;
                shape.go(x, drop.y).line(x - 1., drop.y + 6. * drop.speed);
            }
            let seen = 0.2 + 0.5 * unit(sound.treble * 1.2 + sound.middle * 0.5);
            pen.trace(&shape, 1.2, light.mix(warm, 0.3).clear(seen));
        }
        for bolt in &self.bolts {
            let seen = bolt.strength * (1. - bolt.age).powf(1.2);
            let way = Shape::line_of(&bolt.way);
            pen.trace_round(&way, 7., warm.clear(seen * 0.32));
            pen.trace_round(&way, 2.2, light.light(0.65).clear(seen));
            for arm in &bolt.arms {
                pen.trace_round(&Shape::line_of(arm), 1.3, light.clear(seen * 0.85));
            }
            if let Some([x, _]) = bolt.way.last() {
                pen.oval([*x, stage.height - 2.4], [15., 2.6], 0., light.clear(seen * 0.4));
            }
        }
        for cloud in &self.front {
            cloud.paint(true, time, stage, tones, pen);
        }
    }
}
