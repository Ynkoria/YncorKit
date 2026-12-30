use crate::taskbar::visuals::kit::{near, part_of, unit};
use crate::taskbar::visuals::{Ink, Pen, Stage, Tones, Visual};
use yncorkit_audio::Sound;

const EACH: f32 = 19.;
const TALL: f32 = 11.5;
const FLOWING: u32 = 1;
const DOUBLE: u32 = 2;

#[derive(Default)]
pub struct Elevators {
    lifts: Vec<Lift>,
}

#[derive(Clone, Default)]
struct Lift {
    floor: f32,
    wanted: f32,
    door: f32,
    level: f32,
    waits: f32,
}

struct Shaft {
    x: f32,
    wide: f32,
    ink: Ink,
    has_rider: bool,
}

impl Shaft {
    fn cabin(&self, lift: &Lift, top: f32, tall: f32, pen: &mut Pen) {
        let Self { x, wide, ink, has_rider } = *self;
        let middle = x + wide / 2.;
        pen.rect([middle - 0.5, 2., 1., top - 2.], 0., ink.dark(0.3));
        pen.rect([x + 0.8, top, wide - 1.6, tall], 2., ink.dark(0.4).mix(ink, 0.35 + 0.65 * lift.level));
        let room = wide - 4.6;
        let half = lift.door * room / 2.;
        pen.rect([x + 2.3, top + 2.4, room, tall - 4.], 0., ink.dark(0.72));
        if half > 0.2 {
            let light = ink.light(0.55).clear(0.35 + 0.65 * lift.door);
            pen.rect([middle - half, top + 2.4, half * 2., tall - 4.], 0., light);
            if has_rider && half > 2. {
                let rider = ink.dark(0.75);
                pen.dot(middle, top + tall * 0.44, 1.5, rider);
                pen.rect([middle - 1.7, top + tall * 0.56, 3.4, tall * 0.27], 0., rider);
            }
        }
        pen.rect([middle - 1.6, top - 0.1, 3.2, 1.], 0., ink.light(0.5).clear(0.25 + 0.75 * lift.door));
    }
}

impl Visual for Elevators {
    fn step(&mut self, sound: &Sound, stage: &Stage) {
        let count = stage.count(EACH, 5);
        self.lifts.resize(count, Lift::default());
        for (place, lift) in self.lifts.iter_mut().enumerate() {
            let level = sound.band((place as f32 + 0.5) / count as f32 * 0.96);
            lift.level = near(lift.level, level, stage.passed, 0.05);
            lift.waits -= stage.passed;
            if stage.variant == FLOWING {
                lift.wanted = level;
            } else {
                let wanted = (unit(level * 1.12) * 4.).round() / 4.;
                if wanted != lift.wanted && lift.waits <= 0. {
                    lift.wanted = wanted;
                    lift.waits = stage.choose(0.34, 0.8);
                }
            }
            lift.floor = near(lift.floor, lift.wanted, stage.passed, stage.choose(0.11, 0.45));
            let is_there = (lift.floor - lift.wanted).abs() < 0.07 && level > 0.12;
            let door = if is_there { 1. } else { 0. };
            lift.door = near(lift.door, door, stage.passed, stage.choose(0.16, 0.4));
        }
    }

    fn paint(&self, _: &Sound, stage: &Stage, tones: &Tones, pen: &mut Pen) {
        let (width, height) = (stage.width, stage.height);
        let each = width / self.lifts.len().max(1) as f32;
        let lowest = height - 3. - TALL;
        let way = lowest - 4.;
        for floor in 0..5 {
            pen.rect([0., height - 3. - floor as f32 * way / 4., width, 0.9], 0., tones.0[2].dark(0.72));
        }
        for (place, lift) in self.lifts.iter().enumerate() {
            let ink = tones.at(part_of(place, self.lifts.len()));
            let has_rider = !(place * 5 + 2).is_multiple_of(3);
            let shaft = Shaft { x: place as f32 * each + 1.6, wide: each - 3.2, ink, has_rider };
            let (x, wide) = (shaft.x, shaft.wide);
            pen.rect([x, 2., wide, height - 5.], 0., tones.0[2].dark(0.8).clear(0.4));
            for side in [x - 0.8, x + wide] {
                pen.rect([side, 2., 0.9, height - 5.], 0., ink.dark(0.55));
            }
            if stage.variant == DOUBLE {
                shaft.cabin(lift, lowest - unit(0.54 + lift.floor * 0.5) * way, 9., pen);
                shaft.cabin(lift, lowest - unit(0.42 - lift.floor * 0.42) * way, 9., pen);
                continue;
            }
            let weight = ink.dark(0.5);
            pen.rect([x + wide - 2., 2., 0.7, lift.floor * way + 3.], 0., weight);
            pen.rect([x + wide - 3., 4. + lift.floor * (lowest - 5.), 2.6, 6.], 1., weight);
            shaft.cabin(lift, lowest - lift.floor * way, TALL, pen);
        }
        pen.rect([0., 1., width, 1.6], 0., tones.0[1].dark(0.4));
    }
}
