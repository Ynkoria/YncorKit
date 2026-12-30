use crate::taskbar::visuals::kit::{near, unit, wrap};
use crate::taskbar::visuals::random::Random;
use crate::taskbar::visuals::shape::Shape;
use crate::taskbar::visuals::{Ink, Paint, Pen, Stage, Tones, Visual};
use yncorkit_audio::Sound;

const EACH: f32 = 37.;

#[derive(Clone, Copy)]
enum Sign {
    Note,
    Bolt,
    Heart,
    Cup,
    Moon,
    Arrow,
    Glass,
    Headphones,
}

const SETS: [&[Sign]; 3] = [
    &[Sign::Note, Sign::Heart, Sign::Bolt, Sign::Cup, Sign::Moon, Sign::Glass, Sign::Headphones, Sign::Arrow],
    &[Sign::Arrow],
    &[Sign::Note, Sign::Headphones],
];

#[derive(Default)]
pub struct Neon {
    lamps: Vec<Lamp>,
}

struct Lamp {
    glow: f32,
    is_on: bool,
    since: f32,
    phase: f32,
}

impl Sign {
    fn outlines(self) -> [Shape; 2] {
        let (mut first, mut second) = (Shape::default(), Shape::default());
        match self {
            Self::Note => {
                first.points(&[[-4., 9.], [-4., -11.], [8., -13.], [8., 7.]]).points(&[[-4., -6.], [8., -8.]]);
                second.oval([-7., 9.], [3.4, 2.6], -0.3).oval([5., 7.], [3.4, 2.6], -0.3);
            }
            Self::Bolt => {
                let points = [[3., -14.], [-7., 2.], [0., 2.], [-3., 14.], [8., -3.], [1., -3.]];
                first.points(&points).close();
            }
            Self::Heart => {
                first
                    .go(0., 12.)
                    .curve([-17., 0.], [-12., -13.], [-5., -11.])
                    .bend([-1., -10.], [0., -5.])
                    .bend([1., -10.], [5., -11.])
                    .curve([12., -13.], [17., 0.], [0., 12.]);
                second.go(-7., -3.).bend([-7., -7.], [-4., -7.5]);
            }
            Self::Cup => {
                first.go(-10., -2.).line(6., -2.).bend([6., 11.], [-2., 11.]).bend([-10., 11.], [-10., -2.]);
                first.go(6., 0.).curve([13., -1.], [12., 8.], [4., 7.]);
                for x in [-6., 1.] {
                    second.go(x, -6.).bend([x - 3., -9.], [x, -11.]).bend([x + 2., -13.], [x, -15.]);
                }
            }
            Self::Moon => {
                first
                    .go(4., -13.)
                    .curve([-15., -12.], [-14., 13.], [6., 12.])
                    .curve([-4., 7.], [-5., -7.], [4., -13.]);
                second.points(&[[8., -6.], [8., 2.]]).points(&[[4., -2.], [12., -2.]]);
            }
            Self::Arrow => {
                let points = [[-12., -5.], [1., -5.], [1., -12.], [13., 0.], [1., 12.], [1., 5.], [-12., 5.]];
                first.points(&points).close();
                second.points(&[[-8., 0.], [6., 0.]]);
            }
            Self::Glass => {
                first.points(&[[-10., -12.], [10., -12.], [0., 1.]]).close();
                first.points(&[[0., 1.], [0., 12.]]).points(&[[-6., 12.], [6., 12.]]);
                second.points(&[[-5., -7.], [5., -7.]]).points(&[[5., -12.], [10., -17.]]);
            }
            Self::Headphones => {
                first.go(-10., 4.).curve([-13., -17.], [13., -17.], [10., 4.]);
                second.round([-13., 1., 5., 10.], 2.).round([8., 1., 5., 10.], 2.);
            }
        }
        [first, second]
    }
}

fn tube(pen: &mut Pen, shape: &Shape, ink: Ink, glow: f32) {
    if glow > 0.04 {
        pen.trace_round(shape, 8., ink.clear(0.13 * glow));
        pen.trace_round(shape, 4.4, ink.clear(0.3 * glow));
    }
    pen.trace_round(shape, 1.7, ink.dark(0.62).mix(ink.light(0.45), glow));
}

impl Visual for Neon {
    fn step(&mut self, sound: &Sound, stage: &Stage) {
        let count = stage.count(EACH, 2);
        if self.lamps.len() != count {
            let mut random = Random::new(31);
            let lamp = |_| Lamp { glow: 0., is_on: false, since: 9., phase: random.next() * 9. };
            self.lamps = (0..count).map(lamp).collect();
        }
        for (place, lamp) in self.lamps.iter_mut().enumerate() {
            let at = |away: f32| sound.band((place as f32 + away) / count as f32 * 0.94);
            let level = (at(0.3) + at(0.7)) / 2.;
            let is_on = level > if lamp.is_on { 0.2 } else { 0.34 };
            if is_on && !lamp.is_on {
                lamp.since = 0.;
            }
            lamp.is_on = is_on;
            lamp.since += stage.passed;
            let flickers = !stage.is_calm && lamp.since < 0.26;
            let is_bright = (lamp.since * 95. + lamp.phase).sin() > -0.1;
            let flicker = if !flickers { 1. } else if is_bright { 0.85 } else { 0.22 };
            let wanted = if is_on { flicker * (0.5 + 0.5 * unit(level * 1.25)) } else { 0. };
            let time = stage.choose(if is_on { 0.03 } else { 0.22 }, 0.5);
            lamp.glow = near(lamp.glow, wanted, stage.passed, time);
        }
    }

    fn paint(&self, _: &Sound, stage: &Stage, tones: &Tones, pen: &mut Pen) {
        let each = stage.width / self.lamps.len().max(1) as f32;
        let height = stage.height;
        let set = SETS[stage.variant as usize % SETS.len()];
        let metal = tones.0[2].dark(0.7);
        pen.rect([0., 3., stage.width, 1.4], 0., metal);
        for (place, lamp) in self.lamps.iter().enumerate() {
            let x = each * (place as f32 + 0.5);
            let outlines = set[place % set.len()].outlines();
            let at = place as f32 * 0.37;
            let inks = [tones.at(wrap(at, 1.01)), tones.at(wrap(at + 0.5, 1.01))];
            for away in [-8., 7.] {
                pen.rect([x + away, 3., 1.2, 5.], 0., metal);
            }
            let floor = Paint::down(height - 7., height, inks[0].clear(0.), inks[0].clear(0.3 * lamp.glow));
            pen.rect([x - 14., height - 7., 28., 8.], 4., floor);
            pen.moved([x, height / 2. + 1.5], 0., [0.98, 0.98], |pen| {
                tube(pen, &outlines[0], inks[0], lamp.glow);
                tube(pen, &outlines[1], inks[1], lamp.glow * 0.9);
            });
        }
    }
}
