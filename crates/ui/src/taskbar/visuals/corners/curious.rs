use super::{Figure, Spot};
use crate::taskbar::visuals::kit::{near, unit};
use crate::taskbar::visuals::shape::Shape;
use crate::taskbar::visuals::{Ink, Pen, Tones, WHITE};
use std::f32::consts::PI;
use yncorkit_audio::Sound;

const RABBIT: u32 = 1;
const BEAR: u32 = 2;
const SIDES: [f32; 2] = [-1., 1.];
const MIDDLE: f32 = 100.;
const BLINK: f32 = -0.13;

#[derive(Debug, Default)]
pub struct Curious {
    time: Option<f32>,
    awake: f32,
    beat: f32,
    is_left: bool,
    tilt: f32,
    treble: f32,
    blink: f32,
    paw: f32,
    bass: f32,
}

struct Coat {
    dark: Ink,
    fur: Ink,
    light: Ink,
    ink: Ink,
}

impl Coat {
    fn new(tones: &Tones) -> Self {
        let deep = tones.0[2];
        Self { dark: deep.dark(0.4), fur: deep.dark(0.14), light: tones.0[0].light(0.25), ink: deep.dark(0.8) }
    }
}

impl Curious {
    fn paint_tail(&self, coat: &Coat, pen: &mut Pen) {
        let (time, up, wide) = (self.time.unwrap_or_default(), self.awake, 0.3 + self.bass);
        let mut tail = Shape::default();
        tail.go(206., -6.).curve(
            [222., 40. + 30. * up],
            [196. + (time * 2.1).sin() * 22. * wide, 76. + 46. * up],
            [214. + (time * 2.1 - 0.8).sin() * 30. * wide, 104. + 58. * up],
        );
        pen.trace_round(&tail, 17., coat.dark);
        pen.trace_round(&tail, 10., coat.fur);
    }

    fn paint_ears(&self, variant: u32, coat: &Coat, inner: Ink, pen: &mut Pen) {
        for side in SIDES {
            let flutter = (self.time.unwrap_or_default() * 17. + side).sin() * 0.09 * self.treble;
            let turn = side * 0.06 * self.beat + flutter - side * 0.32;
            pen.moved([side * 33., 30.], turn, [1., 1.], |pen| match variant {
                RABBIT => pen.moved([0., 0.], side * 0.14, [1., 1.], |pen| {
                    let tall = 44. + 14. * self.awake;
                    pen.oval([0., tall * 0.72], [13., tall], 0., coat.dark);
                    pen.oval([0., tall * 0.78], [6.6, tall * 0.76], 0., inner);
                }),
                BEAR => {
                    pen.dot(side * 3., 10., 19., coat.dark);
                    pen.dot(side * 3., 11., 11., inner);
                }
                _ => {
                    let mut ear = Shape::default();
                    ear.go(-19., -8.).bend([-10., 24.], [1., 42.]).bend([14., 22.], [19., -8.]);
                    pen.fill(&ear, coat.dark);
                    let mut ear = Shape::default();
                    ear.go(-10., -2.).bend([-5., 16.], [1., 29.]).bend([8., 14.], [10., -2.]);
                    pen.fill(&ear, inner);
                }
            });
        }
    }

    fn paint_eyes(&self, coat: &Coat, pen: &mut Pen) {
        let open = if self.blink < 0. { 0.06 } else { unit(self.awake * 1.5 - 0.12) };
        for side in SIDES {
            let x = side * 25.;
            if open < 0.14 {
                let mut lid = Shape::default();
                lid.arc([x, 9.], [8.5, 8.5], 0., [PI * 1.12, PI * 1.88]);
                pen.trace_round(&lid, 3., coat.light);
                continue;
            }
            let pupil = (13. * open).min(8.);
            pen.oval([x, 7.], [12.5, 13.5 * open], 0., WHITE);
            pen.oval([x + 3. + self.tilt * 1.5, 7.], [7.4, pupil], 0., coat.ink);
            pen.dot(x + 5.4, 7. + pupil * 0.4, 2.3, WHITE);
        }
    }

    fn paint_mouth(&self, sound: &Sound, coat: &Coat, pen: &mut Pen) {
        let mut nose = Shape::default();
        nose.go(-6., -9.)
            .bend([0., -6.], [6., -9.])
            .bend([4., -15.], [0., -16.])
            .bend([-4., -15.], [-6., -9.]);
        pen.fill(&nose, coat.ink);
        let open = sound.middle * 9. * self.awake;
        if open > 1.5 {
            pen.oval([0., -23. - open * 0.3], [6., open * 0.75], 0., coat.ink);
        }
        let mut smile = Shape::default();
        smile.go(-10., -20.).bend([-5., -25.], [0., -19.]).bend([5., -25.], [10., -20.]);
        pen.trace_round(&smile, 2., coat.ink);
    }

    fn paint_whiskers(&self, coat: &Coat, pen: &mut Pen) {
        let shake = (self.time.unwrap_or_default() * 20.).sin() * 2. * self.treble;
        for (side, high) in SIDES.into_iter().flat_map(|side| SIDES.map(|high| (side, high))) {
            let from = [side * 31., -15. + high * 3.];
            pen.stick(from, [side * 56., -14. + high * 8. + shake], 1.3, coat.light.clear(0.8));
        }
    }

    fn paint_headphones(&self, tones: &Tones, pen: &mut Pen) {
        let [light, middle, _] = tones.0;
        let mut bow = Shape::default();
        bow.arc([0., 2.], [64., 54.], 0., [0.12 * PI, 0.88 * PI]);
        pen.trace_round(&bow, 7., middle.dark(0.2));
        let mut shine = Shape::default();
        shine.arc([0., 3.], [65., 55.], 0., [0.16 * PI, 0.84 * PI]);
        pen.trace_round(&shine, 2.2, middle.light(0.35));
        let grown = 0.4 + 0.6 * self.bass;
        for side in SIDES {
            pen.rect([side * 62. - 11., -17., 22., 37.], 10., middle.dark(0.45));
            pen.rect([side * 65. - 9., -14., 18., 31.], 8., middle);
            pen.rect([side * 66. - 4.5, -9. * grown, 9., 21. * grown], 4., light.light(0.2));
        }
    }

    fn paint_paws(&self, coat: &Coat, pen: &mut Pen) {
        for side in SIDES {
            let lift = if side > 0. { self.paw } else { 1. - self.paw };
            let (x, y) = (MIDDLE + side * 37., 6. + lift * 15. * self.awake);
            pen.oval([x, y], [20., 15.], 0., coat.dark);
            pen.oval([x, y + 1.], [15.5, 11.], 0., coat.light);
            for toe in [-5., 5.] {
                pen.stick([x + toe, y - 9.], [x + toe, y - 3.], 2., coat.dark);
            }
        }
    }
}

impl Figure for Curious {
    fn step(&mut self, sound: &Sound, spot: &Spot) {
        let passed = spot.passed;
        let time = self.time.get_or_insert(spot.place() * 1.3);
        *time += passed;
        self.awake = near(self.awake, unit(sound.power * 2.1), passed, 0.45);
        self.beat = near(self.beat, sound.beat, passed, 0.045);
        self.is_left ^= sound.hit > 0.;
        let way = if self.is_left { 1. } else { -1. };
        self.tilt = near(self.tilt, way * (0.35 + 0.65 * unit(sound.power * 2.)), passed, spot.choose(0.12, 0.4));
        self.treble = near(self.treble, sound.treble, passed, 0.09);
        self.blink -= passed;
        if self.blink < BLINK {
            self.blink = 1.6 + (*time * 3.7) % 2.6;
        }
        self.paw = near(self.paw, f32::from(self.is_left), passed, spot.choose(0.06, 0.2));
        self.bass = near(self.bass, sound.bass, passed, 0.2);
    }

    fn paint(&self, sound: &Sound, spot: &Spot, tones: &Tones, pen: &mut Pen) {
        let coat = Coat::new(tones);
        if spot.variant == 0 {
            self.paint_tail(&coat, pen);
        } else {
            pen.dot(178., 10. + 6. * self.bass, 17., coat.light);
        }
        pen.oval([MIDDLE, -22.], [74., 58. + 34. * self.awake], 0., coat.dark);
        let head = [MIDDLE, 30. + 44. * self.awake - 6. * self.beat];
        pen.moved(head, -0.1 + self.tilt * 0.11 * self.awake, [1., 1.], |pen| {
            self.paint_ears(spot.variant, &coat, tones.0[1], pen);
            pen.oval([0., 0.], [61., 49.], 0., coat.dark);
            pen.oval([0., 3.], [57., 44.], 0., coat.fur);
            pen.oval([0., -17.], [27., 19.], 0., coat.light);
            self.paint_eyes(&coat, pen);
            self.paint_mouth(sound, &coat, pen);
            if spot.variant != BEAR {
                self.paint_whiskers(&coat, pen);
            }
            self.paint_headphones(tones, pen);
        });
        self.paint_paws(&coat, pen);
    }
}
