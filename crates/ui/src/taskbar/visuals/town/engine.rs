use crate::taskbar::visuals::kit::{life, near, part_of, wrap};
use crate::taskbar::visuals::shape::Shape;
use crate::taskbar::visuals::{Ink, Paint, Pen, Stage, Tones, Visual};
use std::f32::consts::TAU;
use yncorkit_audio::Sound;

const EACH: f32 = 27.;
const CRANK: f32 = 5.6;
const ROD: f32 = 17.;
const LEANING: u32 = 1;
const UPSIDE_DOWN: u32 = 2;

#[derive(Default)]
pub struct Engine {
    turn: f32,
    fires: Vec<f32>,
}

struct Cylinder {
    turn: f32,
    fire: f32,
    level: f32,
    wide: f32,
    ink: Ink,
}

impl Cylinder {
    fn paint(&self, tones: &Tones, pen: &mut Pen) {
        let Self { turn, fire, level, wide, ink } = *self;
        let light = tones.0[0];
        let (x, y) = (turn.cos() * CRANK, turn.sin() * CRANK);
        let top = y - (ROD * ROD - x * x).sqrt();
        let left = -wide / 2.;
        pen.rect([left, -34., wide, 23.], 0., tones.0[2].dark(0.82));
        if fire > 0.02 {
            let room = [left, -34., wide, (top + 29.).max(0.)];
            pen.rect(room, 0., Paint::down(-34., top - 5., light.light(0.55).clear(fire), ink.clear(0.35 * fire)));
            pen.dot(0., -33., 1.4 + fire * 2., light.light(0.7).clear(fire));
        }
        let wall = ink.dark(0.42);
        pen.rect([left - 2., -36., 2., 26.], 0., wall);
        pen.rect([wide / 2., -36., 2., 26.], 0., wall);
        pen.rect([left - 2., -36., wide + 4., 2.], 0., wall);
        for rib in 0..3 {
            let y = -31. + rib as f32 * 6.;
            pen.rect([left - 3.6, y, 1.8, 2.2], 0., ink.dark(0.5));
            pen.rect([wide / 2. + 1.8, y, 1.8, 2.2], 0., ink.dark(0.5));
        }
        pen.trace_round(&Shape::line_of(&[[x, y], [0., top]]), 2.4, light.dark(0.3));
        pen.rect([left + 0.7, top - 5., wide - 1.4, 9.], 1.6, ink.dark(0.3).mix(ink.light(0.12), level));
        for y in [top - 2.8, top - 0.9] {
            pen.rect([left + 0.7, y, wide - 1.4, 0.9], 0., ink.dark(0.6));
        }
        pen.dot(0., 0., CRANK + 1.6, tones.0[1].dark(0.35));
        pen.dot(-x * 0.55, -y * 0.55, 2., tones.0[2].dark(0.75));
        pen.dot(x, y, 1.9, light);
    }
}

impl Visual for Engine {
    fn step(&mut self, sound: &Sound, stage: &Stage) {
        let count = stage.count(EACH, 4);
        self.fires.resize(count, 0.);
        let life = life(sound);
        let push = stage.choose(sound.beat * 7. * life, 0.);
        self.turn += stage.passed * (stage.choose(6.6, 2.6) * life * (0.6 + sound.power) + push);
        self.turn %= TAU * 8.;
        for (place, fire) in self.fires.iter_mut().enumerate() {
            let turn = wrap(self.turn + place as f32 * TAU * 3. / 8., TAU);
            *fire = if turn > 4.5 && turn < 5.3 {
                fire.max(sound.band((place as f32 + 0.5) / count as f32 * 0.95) * life)
            } else {
                near(*fire, 0., stage.passed, stage.choose(0.13, 0.4))
            };
        }
    }

    fn paint(&self, sound: &Sound, stage: &Stage, tones: &Tones, pen: &mut Pen) {
        let count = self.fires.len();
        let each = stage.width / count.max(1) as f32;
        let is_turned = stage.variant == UPSIDE_DOWN;
        let (start, grow) = if is_turned { (stage.height, -1.) } else { (0., 1.) };
        pen.moved([0., start], 0., [1., grow], |pen| {
            let shaft = stage.height - 9.;
            pen.rect([0., shaft - 1.8, stage.width, 3.6], 0., tones.0[2].dark(0.68));
            for (place, fire) in self.fires.iter().enumerate() {
                let cylinder = Cylinder {
                    turn: self.turn + place as f32 * TAU * 3. / 8.,
                    fire: *fire,
                    level: sound.band((place as f32 + 0.5) / count as f32 * 0.95),
                    wide: (each - 7.).min(17.),
                    ink: tones.at(part_of(place, count)),
                };
                let lean = if stage.variant != LEANING { 0. } else if place % 2 == 1 { 0.2 } else { -0.2 };
                pen.moved([(place as f32 + 0.5) * each, shaft], lean, [1., 1.], |pen| cylinder.paint(tones, pen));
            }
        });
    }
}
