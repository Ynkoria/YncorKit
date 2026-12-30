use super::flow::{Flow, Layout, NIGHT, ease};
use crate::taskbar::visuals::kit::{mix, unit};
use crate::taskbar::visuals::random::Random;
use crate::taskbar::visuals::shape::Shape;
use crate::taskbar::visuals::{Ink, Paint, Pen, Stage, Tones, Visual};
use std::f32::consts::PI;
use yncorkit_audio::Sound;

const GEESE: u32 = 1;
const BUTTERFLIES: u32 = 2;
const BODY: u32 = 0x17131a;

#[derive(Default)]
pub struct Birds {
    flow: Flow,
    layout: Layout,
    random: Random,
    flock: Vec<[f32; 4]>,
    flyers: Vec<Flyer>,
    clouds: Vec<[f32; 4]>,
    open: f32,
    scatter: f32,
    wings: f32,
}

struct Flyer {
    place: f32,
    x: f32,
    y: f32,
    beat: f32,
    part: f32,
    tone: f32,
    level: f32,
}

impl Birds {
    fn lay_out(&mut self, stage: &Stage) {
        let (width, random) = (stage.width, &mut self.random);
        self.flock.clear();
        self.flyers.clear();
        let count = match stage.variant {
            GEESE => (width / 20.).clamp(5., 41.) as usize | 1,
            BUTTERFLIES => ((width / 27.) as usize).max(4),
            _ => {
                let bird = |_| [random.next(), random.next() * 2. - 1., random.next(), random.next() * 9.];
                self.flock = (0..(170. + width * 0.3).min(420.) as usize).map(bird).collect();
                0
            }
        };
        let is_geese = stage.variant == GEESE;
        let flyer = |place: usize| Flyer {
            place: place as f32,
            x: (place as f32 + 0.5) / count as f32,
            y: 0.35 + 0.3 * random.next(),
            beat: if is_geese { place as f32 * 0.7 } else { random.next() * 9. },
            part: if is_geese { place as f32 / count as f32 } else { random.next() },
            tone: random.next(),
            level: 0.,
        };
        self.flyers = (0..count).map(flyer).collect();
        let cloud = |_| {
            let (x, y) = (random.next() * width, random.next() * stage.height);
            [x, y, 14. + random.next() * 22., random.next()]
        };
        self.clouds = (0..(width / 60.) as usize + 2).map(cloud).collect();
    }

    fn starlings(&self, stage: &Stage, tones: &Tones, pen: &mut Pen) {
        let (width, height, time) = (stage.width, stage.height, self.flow.time);
        let (sun, sun_x, sun_y) = (11. + 2.5 * self.open, width * 0.8, height * 0.62);
        pen.dot(sun_x, sun_y, sun + 6., tones.0[1].clear(0.14));
        let glow = Paint::down(sun_y - sun, sun_y + sun, tones.0[0].clear(0.95), tones.0[1].clear(0.55));
        pen.dot(sun_x, sun_y, sun, glow);
        let mut layers = [Shape::default(), Shape::default(), Shape::default()];
        let long = width * (0.5 + 0.2 * self.open);
        let middle = width * (0.5 + 0.13 * (time * 0.37).sin());
        for [along, across, depth, phase] in &self.flock {
            let angle = along * 5.2 - time * 1.5;
            let twist = (along * 4. + time * 1.1).sin_cos();
            let swell = 1. + 0.45 * (along * 8. - time * 2.2).sin();
            let thick = height * (0.2 + 0.17 * self.open) * (0.35 + 0.65 * (PI * along).sin()) * swell;
            let apart = 1. + 1.1 * self.scatter * depth;
            let x = middle + (along - 0.5) * long * apart + across * 8. * twist.0;
            let y = height * 0.5
                + angle.sin() * height * 0.17
                + across * thick * twist.1 * apart
                + (depth - 0.5) * 4.;
            if y < 1. || y > height - 1. {
                continue;
            }
            let (sin, cos) = ((angle.cos() * height * 0.884).atan2(long) * 0.8).sin_cos();
            let size = 1.5 + depth * 0.9;
            let lift = size * 0.75 * (self.wings + phase * 3.).sin() + 0.4;
            layers[(depth * 3.) as usize % 3]
                .go(x - cos * size + sin * lift, y - sin * size - cos * lift)
                .line(x, y)
                .line(x + cos * size + sin * lift, y + sin * size - cos * lift);
        }
        for (place, shape) in layers.iter().enumerate() {
            let place = place as f32;
            let ink = tones.at(1. - place * 0.5).light(0.15 * place).clear(0.6 + 0.2 * place);
            pen.trace(shape, 1.2, ink);
        }
    }

    fn geese(&self, stage: &Stage, tones: &Tones, pen: &mut Pen) {
        for [x, y, long, depth] in &self.clouds {
            let ink = tones.0[2].clear(0.1 + 0.12 * depth);
            pen.rect([x - long, *y, long * 2., 3. + depth * 3.], 3., ink);
            pen.rect([x - long * 0.5, y - 2.5, *long, 4.], 2., ink);
        }
        let count = self.flyers.len() as f32;
        let (half, apart) = ((count - 1.) / 2., stage.width / (count + 1.5));
        for bird in &self.flyers {
            let far = bird.place - half;
            let row = far.abs() / half.clamp(1., 7.);
            let down = ((row + 1.) % 2. - 1.).abs();
            let x = stage.width / 2. + far * apart;
            let sway = (self.flow.time * 1.6 + bird.place * 0.8).sin() * 1.6;
            let y = mix(9., stage.height - 13., down) + sway - 3. * bird.level;
            let reach = (apart * 0.58).min(9.5) * (0.85 + 0.25 * bird.level);
            let lift = -bird.beat.sin() * (3. + 5.5 * bird.level) - 1.2;
            let mut shape = Shape::default();
            for side in [1., -1.] {
                shape
                    .go(x + side * 0.8, y - 1.6)
                    .bend([x + side * reach * 0.5, y + lift * 1.15 - 2.2], [x + side * reach, y + lift * 0.35])
                    .bend([x + side * reach * 0.5, y + lift * 0.6 + 0.6], [x + side * 0.6, y + 1.7])
                    .close();
            }
            let ink = tones.at(far.abs() / half.max(1.)).light(0.12);
            pen.fill(&shape, ink);
            pen.oval([x, y], [1.5, 3.3], 0., ink);
        }
    }

    fn butterflies(&self, stage: &Stage, tones: &Tones, pen: &mut Pen) {
        let time = self.flow.time;
        for fly in &self.flyers {
            let x = fly.x * stage.width + (time * 1.1 + fly.beat * 0.09 + fly.place).sin() * 6.;
            let y = fly.y * stage.height + (time * 1.9 + fly.place * 2.).sin() * 6. - fly.level * 3.;
            let (size, fold) = (5.5 + 5.5 * fly.level, 0.28 + 0.72 * (fly.beat * 0.8).sin().abs());
            let (lean, ink) = ((time + fly.place * 1.7).sin() * 0.35, tones.at(fly.tone));
            pen.moved([x, y], lean, [1., 1.], |pen| {
                for side in [1., -1.] {
                    let at = |across: f32, down: f32| [side * across * size * fold, down * size];
                    let mut lower = Shape::default();
                    lower
                        .go(0., 0.)
                        .curve(at(0.5, 0.1), at(1., 0.35), at(0.72, 0.92))
                        .curve(at(0.45, 1.15), at(0.15, 0.6), [0., 1.])
                        .close();
                    pen.fill(&lower, ink.toward(NIGHT, 0.25));
                    let mut upper = Shape::default();
                    upper
                        .go(0., 0.)
                        .curve(at(0.25, -0.75), at(0.95, -1.15), at(1.12, -0.8))
                        .curve(at(1.2, -0.3), at(0.7, 0.2), [0., 0.4])
                        .close();
                    pen.fill(&upper, ink.light(0.18));
                    let [x, y] = at(0.78, -0.55);
                    pen.dot(x, y, size * 0.13, ink.light(0.75).clear(0.9));
                }
                let body = Ink::from(BODY);
                pen.line(&[[0., -size * 0.35], [0., size * 0.55]], 1.5, body, body);
            });
        }
    }
}

impl Visual for Birds {
    fn step(&mut self, sound: &Sound, stage: &Stage) {
        if self.layout.changed(stage) {
            self.lay_out(stage);
        }
        let passed = self.flow.step(sound, stage, 0.55 + sound.power * 0.8);
        self.open = ease(self.open, sound.bass, stage, [0.12, 0.6]);
        self.scatter = ease(self.scatter, sound.beat, stage, [0.05, 0.5]);
        self.wings += passed * (9. + 10. * sound.power);
        let [slow, fast] = if stage.variant == BUTTERFLIES { [7., 13.] } else { [5., 6.] };
        for flyer in &mut self.flyers {
            flyer.level = ease(flyer.level, sound.band(unit(flyer.part)), stage, [0.06, 0.35]);
            flyer.beat += passed * (slow + fast * flyer.level);
        }
        if stage.variant == GEESE {
            for cloud in &mut self.clouds {
                cloud[0] -= passed * (8. + 16. * cloud[3]);
                if cloud[0] < -40. {
                    cloud[0] += stage.width + 80.;
                }
            }
        }
    }

    fn paint(&self, _: &Sound, stage: &Stage, tones: &Tones, pen: &mut Pen) {
        match stage.variant {
            GEESE => self.geese(stage, tones, pen),
            BUTTERFLIES => self.butterflies(stage, tones, pen),
            _ => self.starlings(stage, tones, pen),
        }
    }
}
