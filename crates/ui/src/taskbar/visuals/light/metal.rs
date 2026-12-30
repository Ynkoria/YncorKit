use crate::taskbar::visuals::kit::{mix, near, unit, wide};
use crate::taskbar::visuals::shape::Shape;
use crate::taskbar::visuals::{Paint, Pen, Stage, Tones, Visual, WHITE};
use yncorkit_audio::Sound;

const SIZES: [f32; 3] = [37., 62., 22.];
const LARGE: u32 = 1;
const FLOWING: u32 = 2;
const STEP: f32 = 1.8;
const LOOKS: usize = 9;
const NEAR: f32 = 150.;
const EDGE: [f32; 4] = [0., 0.12, 0.4, 0.9];

pub struct LiquidMetal {
    levels: Vec<f32>,
    time: f32,
}

impl Default for LiquidMetal {
    fn default() -> Self {
        Self { levels: Vec::new(), time: 2. }
    }
}

type Slice = [f32; 3];

fn strength(balls: &[[f32; 2]], x: f32, y: f32) -> f32 {
    let near = balls.iter().filter(|[middle, _]| (x - middle).abs() < NEAR);
    near.map(|[middle, radius]| radius * radius / ((x - middle).powi(2) + y * y).max(0.01)).sum()
}

fn half(balls: &[[f32; 2]], x: f32, most: f32) -> f32 {
    if strength(balls, x, most) > 1. {
        return most;
    }
    let (mut low, mut high) = (0., most);
    for _ in 0..LOOKS {
        let middle = f32::midpoint(low, high);
        if strength(balls, x, middle) > 1. { low = middle } else { high = middle }
    }
    low
}

fn edge(balls: &[[f32; 2]], mut outside: f32, mut inside: f32) -> f32 {
    for _ in 0..LOOKS {
        let middle = f32::midpoint(outside, inside);
        if strength(balls, middle, 0.) > 1. { inside = middle } else { outside = middle }
    }
    inside
}

fn shine(slices: &[Slice], tones: &Tones, pen: &mut Pen) {
    if slices.len() < 3 {
        return;
    }
    let top = slices.iter().fold(f32::MAX, |top, slice| top.min(slice[1]));
    let bottom = slices.iter().fold(f32::MIN, |bottom, slice| bottom.max(slice[2]));
    let mut band = |upper: f32, lower: f32, paint: Paint| {
        let of = |slice: &Slice, part: f32| [slice[0], mix(slice[1], slice[2], part)];
        let points = slices.iter().map(|slice| of(slice, upper));
        let points = points.chain(slices.iter().rev().map(|slice| of(slice, lower)));
        pen.fill(&Shape::of(&points.collect::<Vec<_>>()), paint);
    };
    let [first, second, third] = tones.0;
    band(0., 1., Paint::down(top, bottom, first.light(0.45), second.dark(0.1)));
    band(0.5, 0.93, Paint::down(mix(top, bottom, 0.45), bottom, third.dark(0.72), third.dark(0.05)));
    band(0.14, 0.27, WHITE.clear(0.85).into());
}

impl LiquidMetal {
    fn flow(&self, width: f32, height: f32, tones: &Tones, pen: &mut Pen) {
        let (count, each) = (self.levels.len(), width / self.levels.len().max(1) as f32);
        let slice = |step: usize| {
            let x = step as f32 * 1.6;
            let place = (x / each) as usize;
            let near = place.saturating_sub(1)..(place + 2).min(count);
            let long: f32 = near
                .map(|drop| {
                    let number = drop as f32;
                    let middle = (number + 0.5 + 0.12 * (number * 2.4).sin()) * each;
                    let away = (x - middle) / (each * (0.3 + 0.07 * (number * 5.).sin()));
                    let square = away * away;
                    (3. + self.levels[drop] * (height - 15.)) * (-square * square * 0.7 - square * 0.35).exp()
                })
                .sum();
            [x, -3., (4. + long).min(height - 2.)]
        };
        let slices: Vec<_> = (0..=(width / 1.6) as usize + 1).map(slice).collect();
        shine(&slices, tones, pen);
    }
}

impl Visual for LiquidMetal {
    fn step(&mut self, sound: &Sound, stage: &Stage) {
        let count = stage.count(SIZES[stage.variant as usize % SIZES.len()], 3);
        self.levels.resize(count, 0.);
        self.time += stage.pace() * sound.power * 3.2;
        for (place, level) in self.levels.iter_mut().enumerate() {
            let wanted = unit(wide(sound, (place as f32 + 0.4) / count as f32 * 0.94) * 1.05);
            *level = near(*level, wanted, stage.passed, stage.choose(0.09, 0.4));
        }
    }

    fn paint(&self, _: &Sound, stage: &Stage, tones: &Tones, pen: &mut Pen) {
        let (width, height) = (stage.width, stage.height);
        if stage.variant == FLOWING {
            return self.flow(width, height, tones, pen);
        }
        let (each, grown) = (width / self.levels.len().max(1) as f32, if stage.variant == LARGE { 1.3 } else { 1. });
        let ball = |(place, level): (usize, &f32)| {
            let number = place as f32;
            let sway = 0.34 * (self.time * (0.7 + 0.13 * (place % 4) as f32) + number * 2.1).sin();
            [(number + 0.5 + sway) * each, height * (0.12 + 0.2 * level) * grown]
        };
        let balls: Vec<_> = self.levels.iter().enumerate().map(ball).collect();
        let slice = |x: f32| {
            let half = half(&balls, x, height * 0.5 - 2.);
            let y = height / 2. + (x * 0.03 + self.time).sin() * 2.2;
            [x, y - half, y + half]
        };
        let mut slices: Vec<Slice> = Vec::new();
        for step in 0..=(width / STEP) as usize + 1 {
            let x = step as f32 * STEP;
            if strength(&balls, x, 0.) > 1. {
                if slices.is_empty() && step > 0 {
                    let start = edge(&balls, x - STEP, x);
                    slices.extend(EDGE.map(|away| start + away).into_iter().filter(|at| *at < x).map(slice));
                }
                slices.push(slice(x));
            } else if !slices.is_empty() {
                let end = edge(&balls, x, x - STEP);
                let rest = EDGE.map(|away| end - away).into_iter().rev();
                slices.extend(rest.filter(|at| *at > x - STEP).map(slice));
                shine(&slices, tones, pen);
                slices.clear();
            }
        }
        shine(&slices, tones, pen);
    }
}
