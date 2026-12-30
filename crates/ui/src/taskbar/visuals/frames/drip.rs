use super::{Frame, Lap, follow, newest};
use crate::taskbar::visuals::kit::unit;
use crate::taskbar::visuals::random::Random;
use crate::taskbar::visuals::shape::Shape;
use crate::taskbar::visuals::{Paint, Pen, Tones};
use yncorkit_audio::Sound;

const RARE: u32 = 1;
const WAVY: u32 = 2;
const EDGE: f32 = 0.17;

#[derive(Debug, Default)]
pub struct Drip {
    key: Option<[u32; 4]>,
    random: Random,
    drops: Vec<Drop>,
    beads: Vec<Bead>,
    time: f32,
    wait: f32,
    level: f32,
}

#[derive(Debug)]
struct Drop {
    x: f32,
    wide: f32,
    long: f32,
    kind: f32,
}

#[derive(Debug)]
struct Bead {
    is_right: bool,
    y: f32,
    speed: f32,
    size: f32,
}

impl Drip {
    fn pour(&mut self, lap: &Lap) {
        self.key = Some(lap.key());
        let (rim, mut random) = (lap.rim, Random::new(23));
        let each = rim.thick * if lap.variant == RARE { 2.6 } else { 1.25 };
        let count = ((rim.width / each) as usize).max(1);
        let drop = |place: usize| Drop {
            x: (place as f32 + 0.5 + 0.35 * (random.next() - 0.5)) * rim.width / count as f32,
            wide: rim.thick * (0.17 + 0.13 * random.next()),
            long: 0.1,
            kind: random.next(),
        };
        self.drops = (0..count).map(drop).collect();
        self.beads.clear();
        self.random = random;
    }

    fn top(&self, lap: &Lap) -> Vec<[f32; 2]> {
        let (width, thick) = (lap.rim.width, lap.rim.thick);
        let edge = thick * EDGE;
        let steps = ((width - 2. * edge) / (thick * 0.08)) as usize;
        let mut next = 0;
        let point = |step: usize| {
            let x = edge + step as f32 * thick * 0.08;
            while self.drops.get(next).is_some_and(|drop| x > drop.x + drop.wide * 2.) {
                next += 1;
            }
            let start = edge + thick * 0.05 * (x / thick * 0.8 + self.time * 0.6).sin();
            let near = self.drops[next.min(self.drops.len())..].iter().take(2);
            let deep = near.fold(start, |deep, drop| {
                let away = ((x - drop.x) / drop.wide).abs();
                if away >= 2. {
                    return deep;
                }
                deep.max(edge + thick * 0.03 + drop.long * 0.76 * thick * (-1.3 * away.powf(3.2)).exp())
            });
            [x, deep.min(thick * 0.96)]
        };
        (0..=steps).map(point).collect()
    }

    fn bottom(&self, lap: &Lap) -> Vec<[f32; 2]> {
        let (width, height, thick) = (lap.rim.width, lap.rim.height, lap.rim.thick);
        let edge = thick * EDGE;
        let tall = if lap.variant == WAVY { 0.13 } else { 0.055 } * (0.4 + self.level);
        let steps = ((width - 2. * edge) / (thick * 0.3)) as usize;
        let point = |step: usize| {
            let x = width - edge - step as f32 * thick * 0.3;
            let along = x / thick;
            let wave = (along * 0.62 + self.time * 2.1).sin() + (along * 1.13 - self.time * 1.6).sin() * 0.7;
            [x, height - thick * (0.22 + 0.5 * self.level + tall * wave)]
        };
        (0..=steps).map(point).collect()
    }

    fn side(&self, is_right: bool, lap: &Lap) -> Vec<[f32; 2]> {
        let (width, height, thick) = (lap.rim.width, lap.rim.height, lap.rim.thick);
        let edge = thick * EDGE;
        let phase = if is_right { 2. } else { 0. };
        let steps = ((height - thick * 0.74) / (thick * 0.12)).max(0.) as usize;
        let point = |step: usize| {
            let y = thick * 0.24 + step as f32 * thick * 0.12;
            let start = edge * 0.85 + thick * 0.035 * (y / thick * 0.9 + phase).sin();
            let deep = self.beads.iter().filter(|bead| bead.is_right == is_right).fold(start, |deep, bead| {
                let below = (y - bead.y) / thick;
                if below <= -3. || below >= 0.8 {
                    return deep;
                }
                let swell = if below > 0. { (1. - (below / 0.42).powi(2)).max(0.).sqrt() } else { (below * 1.5).exp() };
                deep.max(edge * 0.8 + thick * bead.size * swell)
            });
            let deep = deep.min(thick * 0.9);
            [if is_right { width - deep } else { deep }, y]
        };
        (0..=steps).map(point).collect()
    }
}

impl Frame for Drip {
    fn step(&mut self, sound: &Sound, lap: &Lap) {
        if self.key != Some(lap.key()) {
            self.pour(lap);
        }
        let (passed, thick) = (lap.passed, lap.rim.thick);
        self.time += passed * (0.5 + 1.4 * sound.power);
        for drop in &mut self.drops {
            let heard = sound.band((drop.kind * 7.) % 1. * 0.92).max(0.).sqrt();
            let wanted = unit(0.1 + 1.15 * heard * (0.35 + 0.65 * drop.kind) + 0.14 * sound.beat * drop.kind);
            follow(&mut drop.long, wanted, passed, [lap.choose(0.13, 0.9), lap.choose(0.55, 0.9)]);
        }
        self.wait -= passed;
        if self.wait < 0. && (sound.hit > 0. || sound.power > 0.15) {
            self.wait = lap.choose(0.28, 0.9);
            self.beads.push(Bead {
                is_right: self.random.next() >= 0.5,
                y: thick * 0.6,
                speed: thick * (1.4 + 2. * self.random.next()),
                size: 0.2 + 0.26 * self.random.next(),
            });
        }
        self.beads.iter_mut().for_each(|bead| bead.y += bead.speed * passed * (0.5 + sound.power * 1.6));
        self.beads.retain(|bead| bead.y < lap.rim.height - thick * 0.3);
        newest(&mut self.beads, 40);
        follow(&mut self.level, sound.bass, passed, [0.2, 0.8]);
    }

    fn paint(&self, _: &Sound, lap: &Lap, tones: &Tones, pen: &mut Pen) {
        let (width, height, thick) = (lap.rim.width, lap.rim.height, lap.rim.thick);
        let [light, middle, deep] = tones.0;
        let paint = Paint::down(0., height, middle, deep);
        let (top, bottom, mut left, right) = (self.top(lap), self.bottom(lap), self.side(false, lap), self.side(true, lap));
        left.reverse();
        let sides = [(&top, [[width, 0.], [0., 0.]]), (&right, [[width, height], [width, 0.]]),
            (&bottom, [[0., height], [width, height]]), (&left, [[0., 0.], [0., height]])];
        for (points, ends) in sides {
            let mut body = Shape::default();
            body.points(points);
            let (first, last) = (points[0], points[points.len() - 1]);
            let is_flat = ends[0][1] == ends[1][1];
            let reach = |end: [f32; 2], from: [f32; 2]| if is_flat { [end[0], from[1]] } else { [from[0], end[1]] };
            for [x, y] in [reach(ends[0], last), ends[0], ends[1], reach(ends[1], first)] {
                body.line(x, y);
            }
            pen.fill(body.close(), paint);
        }
        let edge = light.light(0.15).clear(0.85);
        let mut whole: Vec<_> = top.iter().chain(&right).chain(&bottom).chain(&left).copied().collect();
        whole.push(top[0]);
        for piece in 0..whole.len().div_ceil(80) {
            let to = ((piece + 1) * 80 + 1).min(whole.len());
            pen.trace_round(&Shape::line_of(&whole[piece * 80..to]), thick * 0.05, edge);
        }
        let shine = light.light(0.55).clear(0.8);
        for drop in &self.drops {
            let long = drop.long * 0.76 * thick;
            if long > thick * 0.16 {
                let middle = [drop.x - drop.wide * 0.36, thick * EDGE + long * 0.5];
                pen.oval(middle, [drop.wide * 0.13, (long * 0.3).max(thick * 0.03)], 0., shine);
            }
        }
        for bead in &self.beads {
            let deep = thick * (0.05 + bead.size * 0.55);
            let x = if bead.is_right { width - deep } else { deep };
            pen.dot(x, bead.y + thick * 0.05, thick * bead.size * 0.17, shine);
        }
    }
}
