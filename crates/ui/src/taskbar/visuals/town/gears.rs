use crate::taskbar::visuals::kit::{life, near, unit};
use crate::taskbar::visuals::shape::Shape;
use crate::taskbar::visuals::{Pen, Stage, Tones, Visual};
use std::f32::consts::{PI, TAU};
use yncorkit_audio::Sound;

const SIZES: [f32; 3] = [2.5, 3.5, 1.9];
const TEETH: [&[u32]; 3] = [&[17, 9, 13, 8, 20, 10], &[19, 11, 15, 9], &[15, 9, 21, 11, 13, 19, 9]];
const HEIGHTS: [&[f32]; 3] =
    [&[25., 12., 30., 40., 22., 38.], &[30., 14., 34., 8.], &[24., 38., 20., 9., 30., 22., 40.]];
const TOOTH: [(f32, bool); 4] = [(-0.31, false), (-0.15, true), (0.15, true), (0.31, false)];

#[derive(Default)]
pub struct Gears {
    key: (f32, u32),
    gears: Vec<Gear>,
    speed: f32,
    turn: f32,
}

#[derive(Clone, Copy)]
struct Gear {
    x: f32,
    y: f32,
    teeth: u32,
}

impl Gears {
    fn build(&mut self, width: f32, variant: u32) {
        let set = variant as usize % SIZES.len();
        let (size, teeth, heights) = (SIZES[set], TEETH[set], HEIGHTS[set]);
        self.gears = vec![Gear { x: 6., y: heights[0], teeth: teeth[0] }];
        let mut last = self.gears[0];
        for place in 1.. {
            if last.x > width + 40. {
                break;
            }
            let count = teeth[place % teeth.len()];
            let far = (count + last.teeth) as f32 * size / 2.;
            let down = (heights[place % heights.len()] - last.y).clamp(-far * 0.8, far * 0.8);
            last = Gear { x: last.x + (far * far - down * down).sqrt(), y: last.y + down, teeth: count };
            self.gears.push(last);
        }
    }
}

fn outline(gear: &Gear, turn: f32, size: f32) -> Shape {
    let (radius, each) = (gear.teeth as f32 * size / 2., TAU / gear.teeth as f32);
    let mut points = Vec::with_capacity(gear.teeth as usize * TOOTH.len());
    for tooth in 0..gear.teeth {
        for (away, is_tip) in TOOTH {
            let far = if is_tip { radius + size * 0.86 } else { radius - size * 1.05 };
            let (sin, cos) = (turn + (tooth as f32 + away) * each).sin_cos();
            points.push([gear.x + cos * far, gear.y + sin * far]);
        }
    }
    Shape::of(&points)
}

impl Visual for Gears {
    fn step(&mut self, sound: &Sound, stage: &Stage) {
        if self.key != (stage.width, stage.variant) {
            self.key = (stage.width, stage.variant);
            self.build(stage.width, stage.variant);
        }
        let life = life(sound);
        let push = stage.choose(sound.beat * 0.75 * life, 0.);
        let wanted = life * stage.choose(0.3, 0.16) * (0.5 + sound.bass) + push;
        self.speed = near(self.speed, wanted, stage.passed, 0.05);
        self.turn = (self.turn + stage.passed * self.speed) % (TAU * 1000.);
    }

    fn paint(&self, sound: &Sound, stage: &Stage, tones: &Tones, pen: &mut Pen) {
        let size = SIZES[self.key.1 as usize % SIZES.len()];
        let (mut turn, mut last) = (self.turn, None::<Gear>);
        for gear in &self.gears {
            if let Some(old) = last {
                let way = (gear.y - old.y).atan2(gear.x - old.x);
                let share = old.teeth as f32 * (way - turn) / TAU;
                turn = way + PI - TAU / gear.teeth as f32 * (0.5 - share);
            }
            last = Some(*gear);
            let radius = gear.teeth as f32 * size / 2.;
            if gear.x + radius < -4. || gear.x - radius > stage.width + 4. {
                continue;
            }
            let place = unit(gear.x / stage.width);
            let (level, ink) = (sound.band(place * 0.95), tones.at(place));
            let metal = ink.dark(0.5).mix(ink, 0.1 + 0.75 * level);
            pen.fill(&outline(gear, turn % TAU, size), metal);
            let hole = radius - size * 2.1;
            if hole > 4. {
                pen.dot(gear.x, gear.y, hole, ink.dark(0.8));
                let mut spokes = Shape::default();
                let count = if gear.teeth > 12 { 5 } else { 3 };
                for spoke in 0..count {
                    let (sin, cos) = (turn + spoke as f32 * TAU / count as f32).sin_cos();
                    spokes.go(gear.x, gear.y).line(gear.x + cos * (hole + 0.6), gear.y + sin * (hole + 0.6));
                }
                pen.trace(&spokes, (size * 0.9).max(1.8), metal);
                pen.dot(gear.x, gear.y, (radius * 0.24).max(2.6), metal);
            }
            let pin = ink.dark(0.8).mix(tones.0[0].light(0.45), unit(level * 1.3));
            pen.dot(gear.x, gear.y, (radius * 0.11).max(1.4), pin);
        }
    }
}
