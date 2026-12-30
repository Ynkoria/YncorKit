use crate::taskbar::visuals::kit::{life, mix, near, unit, wrap};
use crate::taskbar::visuals::random::Random;
use crate::taskbar::visuals::shape::Shape;
use crate::taskbar::visuals::{Pen, Stage, Tones, Visual, WHITE};
use yncorkit_audio::Sound;

const JARS: u32 = 1;
const GIFTS: u32 = 2;
const PRESS_AT: f32 = 0.42;

pub struct Factory {
    boxes: Vec<Parcel>,
    random: Random,
    speed: f32,
    way: f32,
    press: f32,
}

struct Parcel {
    x: f32,
    wide: f32,
    tall: f32,
    tone: f32,
    is_sealed: bool,
    flash: f32,
}

impl Default for Factory {
    fn default() -> Self {
        Self { boxes: Vec::new(), random: Random::new(13), speed: 0., way: 0., press: 0. }
    }
}

fn presses(width: f32) -> usize {
    (width / 260.).round().max(1.) as usize
}

fn press_at(place: usize, width: f32) -> f32 {
    (place as f32 + PRESS_AT) * width / presses(width) as f32
}

impl Factory {
    fn fill(&mut self, sound: &Sound, width: f32) {
        let random = &mut self.random;
        let Some(last) = self.boxes.last() else {
            let mut x = width - 8.;
            while x > -10. {
                let wide = 11. + random.next() * 10.;
                self.boxes.push(Parcel {
                    x,
                    wide,
                    tall: 8. + random.next() * 9.,
                    tone: random.next(),
                    is_sealed: x > width * 0.3,
                   
                    flash: 0.,
                });
                x -= wide + 5. + random.next() * 3.;
            }
            return;
        };
        let edge = last.x - last.wide / 2.;
        if edge > 2. {
            let wide = 10. + sound.bass * 15. + random.next() * 2.;
            let tone = if sound.bass > sound.treble * 1.25 {
                0.85
            } else if sound.middle > sound.treble {
                0.45
            } else {
                0.08
            };
            let tall = 6. + unit(sound.loudness * 0.75 + sound.power * 0.5) * 15.;
            let x = edge - wide / 2. - 5. - random.next() * 3.;
            self.boxes.push(Parcel { x, wide, tall, tone, is_sealed: false, flash: 0. });
        }
    }

    fn parcel(&self, parcel: &Parcel, belt: f32, variant: u32, tones: &Tones, pen: &mut Pen) {
        let ink = tones.at(parcel.tone);
        let light = tones.0[0];
        let (wide, tall) = (parcel.wide, parcel.tall * (1. - 0.16 * parcel.flash));
        let (x, y) = (parcel.x - wide / 2., belt - tall);
        let is_sealed = parcel.is_sealed;
        let body = ink.dark(if is_sealed { 0.12 } else { 0.5 });
        if parcel.flash > 0.03 {
            pen.rect([x - 3., y - 3., wide + 6., tall + 5.], 4., light.clear(0.3 * parcel.flash));
        }
        if variant == JARS {
            pen.rect([x, y + 2., wide, tall - 2.], 3., ink.light(0.2).clear(0.22));
            let (empty, full) = if is_sealed { (0.14, 0.86) } else { (0.45, 0.55) };
            pen.rect([x + 1., y + 2. + (tall - 3.) * empty, wide - 2., (tall - 3.) * full], 2.4, body);
            pen.rect([x + 1.5, y - 0.4, wide - 3., 2.8], 1., light.dark(if is_sealed { 0.15 } else { 0.6 }));
            pen.rect([x + 2.2, y + 4.4, 1.1, (tall - 8.).max(1.)], 0., WHITE.clear(0.35));
            return;
        }
        pen.rect([x, y, wide, tall], 1.6, body);
        pen.rect([x + 0.6, y + 0.5, wide - 1.2, 1.5], 0., body.light(0.18));
        let tape = if is_sealed { light.light(0.4) } else { ink.dark(0.68) };
        if variant == GIFTS {
            pen.rect([parcel.x - 1.2, y, 2.4, tall], 0., tape);
            pen.rect([x, y + tall * 0.42, wide, 2.], 0., tape);
            if is_sealed {
                let mut bow = Shape::default();
                bow.oval([parcel.x - 2.8, y - 1.6], [2.8, 1.7], 0.5);
                bow.oval([parcel.x + 2.8, y - 1.6], [2.8, 1.7], -0.5);
                pen.fill(&bow, tape);
            }
            return;
        }
        pen.rect([parcel.x - 1.4, y, 2.8, (tall * 0.35).min(5.)], 0., ink.dark(if is_sealed { 0.42 } else { 0.62 }));
        if is_sealed {
            pen.dot(parcel.x, belt - tall * 0.38, (tall * 0.2).min(3.2), tape);
        }
    }

    fn belt(&self, belt: f32, width: f32, tones: &Tones, pen: &mut Pen) {
        let iron = tones.0[1].dark(0.5);
        pen.rect([-6., belt, width + 12., 3.], 1.5, iron);
        pen.rect([-6., belt + 6.4, width + 12., 2.], 1., iron);
        let mut x = wrap(self.way, 8.) - 8.;
        while x < width {
            pen.rect([x, belt + 0.5, 1.2, 2.], 0., tones.0[1].dark(0.78));
            x += 8.;
        }
        let mut x = 7.;
        while x < width {
            let (sin, cos) = (self.way / 3. + x).sin_cos();
            pen.dot(x, belt + 5., 3., tones.0[0].dark(0.5));
            pen.dot(x + cos * 1.5, belt + 5. + sin * 1.5, 0.9, tones.0[2].dark(0.85));
            x += 16.;
        }
    }

    fn presses(&self, belt: f32, sound: &Sound, width: f32, tones: &Tones, pen: &mut Pen) {
        for place in 0..presses(width) {
            let x = press_at(place, width);
            let under = self.boxes.iter().filter(|parcel| (parcel.x - x).abs() < parcel.wide / 2. + 7.);
            let lowest = under.fold(belt - 6., |low, parcel| low.min(belt - parcel.tall));
            let y = mix(9., lowest - 4.4, self.press);
            pen.rect([x - 10., 0., 20., 7.], 2., tones.0[2].dark(0.5));
            pen.rect([x - 2.2, 6., 4.4, y - 5.], 0., tones.0[0].dark(0.35));
            pen.rect([x - 9.5, y, 19., 4.6], 1.6, tones.0[1].mix(tones.0[0].light(0.3), self.press));
            for away in [-6., 0., 6.] {
                let level = unit(sound.band(0.3 + away * 0.03) * 1.3);
                pen.dot(x + away, 3.4, 1.1, tones.0[0].clear(0.25 + 0.75 * level));
            }
        }
    }
}

impl Visual for Factory {
    fn step(&mut self, sound: &Sound, stage: &Stage) {
        let width = stage.width;
        self.speed = near(self.speed, life(sound), stage.passed, 0.18);
        let way = stage.passed * stage.choose(46., 20.) * self.speed;
        self.way = (self.way + way) % 48_000.;
        for parcel in &mut self.boxes {
            parcel.x += way;
            parcel.flash *= (-stage.passed / stage.choose(0.4, 0.9)).exp();
        }
        self.fill(sound, width);
        self.boxes.retain(|parcel| parcel.x < width + 16.);
        let has_hit = sound.hit > 0.;
        self.press = if has_hit { 0.985 } else { near(self.press, 0., stage.passed, stage.choose(0.13, 0.4)) };
        if !has_hit {
            return;
        }
        for place in 0..presses(width) {
            let x = press_at(place, width);
            for parcel in self.boxes.iter_mut().filter(|parcel| (parcel.x - x).abs() < parcel.wide / 2. + 7.) {
                (parcel.is_sealed, parcel.flash) = (true, 1.);
            }
        }
    }

    fn paint(&self, sound: &Sound, stage: &Stage, tones: &Tones, pen: &mut Pen) {
        let (width, belt) = (stage.width, stage.height - 11.);
        let beam = tones.0[2].dark(0.74);
        pen.rect([0., 2., width, 2.4], 0., beam);
        for place in 0..(width / 40.).ceil() as usize {
            pen.rect([place as f32 * 40. + 18., 0., 2., 3.], 0., beam);
        }
        for parcel in &self.boxes {
            self.parcel(parcel, belt, stage.variant, tones, pen);
        }
        self.belt(belt, width, tones, pen);
        self.presses(belt, sound, width, tones, pen);
    }
}
