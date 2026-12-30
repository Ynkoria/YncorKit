use super::carriages::{Carriage, car, freight, wheel};
use crate::taskbar::visuals::kit::{life, unit, wrap};
use crate::taskbar::visuals::random::Random;
use crate::taskbar::visuals::shape::Shape;
use crate::taskbar::visuals::{Paint, Pen, Stage, Tones, Visual};
use yncorkit_audio::Sound;

const LONG: f32 = 46.;
const STEAM: u32 = 1;
const FREIGHT: u32 = 2;
const MOST_PUFFS: usize = 18;

pub struct Train {
    way: f32,
    puffs: Vec<Puff>,
    random: Random,
}

struct Puff {
    x: f32,
    y: f32,
    speed: f32,
    age: f32,
    strength: f32,
}

impl Default for Train {
    fn default() -> Self {
        Self { way: 0., puffs: Vec::new(), random: Random::new(9) }
    }
}

impl Train {
    fn scenery(&self, stage: &Stage, tones: &Tones, rail: f32, pen: &mut Pen) {
        let width = stage.width;
        let house = tones.0[2].dark(0.8);
        let far = self.way * 0.18;
        for place in -1..(width / 34. + 1.) as i32 {
            let number = place as f32 + (far / 34.).floor();
            let left = place as f32 * 34. - wrap(far, 34.);
            let tall = 8. + wrap(number * 7.3, 13.);
            pen.rect([left + 6., rail - tall - 6., 22., tall + 6.], 0., house);
            pen.rect([left + 14., rail - tall - 10., 8., 5.], 0., house);
        }
        let pole = tones.0[1].dark(0.68);
        let mut x = 88. - wrap(self.way * 0.75, 88.);
        while x < width + 4. {
            pen.rect([x, 6., 1.6, rail - 6.], 0., pole);
            x += 88.;
        }
        if stage.variant == 0 {
            pen.rect([0., 6., width, 0.9], 0., pole);
        }
        let track = tones.0[1].dark(0.5);
        pen.rect([0., rail + 1.6, width, 1.3], 0., track);
        let mut x = -wrap(self.way, 9.);
        while x < width {
            pen.rect([x, rail + 2.8, 4., 2.], 0., track);
            x += 9.;
        }
    }

    fn steam_engine(&self, [back, front, top, rail]: [f32; 4], sound: &Sound, tones: &Tones, pen: &mut Pen) {
        let steam = tones.0[0].light(0.35);
        for puff in self.puffs.iter().filter(|puff| puff.age > 0.) {
            let ink = steam.clear(0.42 * (1. - puff.age) * puff.strength);
            pen.dot(front - 9. - puff.x, top + 1. - puff.y, 2.4 + puff.age * 8., ink);
        }
        let body = tones.0[1];
        pen.rect([back, top + 1., 14., 22.], 2., body.dark(0.35));
        let window = tones.0[0].dark(0.7).mix(tones.0[0].light(0.3), unit(sound.middle * 1.8));
        pen.rect([back + 3.5, top + 5., 7., 7.], 1.4, window);
        pen.rect([back - 1.5, top - 0.6, 17., 2.4], 0., body.dark(0.5));
        pen.rect([back + 11., top + 9., 27., 14.], 5., body.dark(0.18));
        let iron = body.dark(0.45);
        pen.rect([front - 12., top + 2., 6., 8.], 0., iron);
        pen.rect([front - 13.5, top + 1., 9., 2.2], 0., iron);
        pen.rect([back + 18., top + 6., 6., 5.], 2.5, iron);
        for (x, radius) in [(7., 4.6), (18., 4.6), (30., 3.)] {
            wheel(pen, [back + x, rail], radius, self.way, tones);
        }
        let (sin, cos) = (self.way / 4.6).sin_cos();
        let (x, y) = (back + cos * 2.6, rail - 3. + sin * 2.6);
        pen.line(&[[x + 7., y], [x + 18., y]], 1.3, tones.0[0], tones.0[0]);
    }

    fn engine(&self, [back, front, top, rail]: [f32; 4], sound: &Sound, tones: &Tones, is_electric: bool, pen: &mut Pen) {
        let (body, light) = (tones.0[1].dark(0.18), tones.0[0]);
        let mut shape = Shape::default();
        shape
            .go(back + 1., top + 2.)
            .line(front - 15., top + 2.)
            .bend([front - 3., top + 4.], [front, top + 19.])
            .line(front, top + 24.)
            .line(back + 1., top + 24.)
            .close();
        pen.fill(&shape, body);
        let glass = light.dark(0.7).mix(light.light(0.35), 0.35 + 0.65 * unit(sound.middle * 1.5));
        let mut shape = Shape::default();
        shape
            .go(front - 17., top + 5.5)
            .line(front - 13., top + 5.5)
            .bend([front - 7., top + 7.], [front - 5., top + 13.])
            .line(front - 17., top + 13.)
            .close();
        pen.fill(&shape, glass);
        pen.rect([back + 6., top + 6., 6., 7.], 1.4, glass);
        pen.rect([back + 2., top + 17., front - back - 4., 1.3], 0., body.light(0.3));
        if is_electric {
            let arm = light.dark(0.35);
            pen.line(&[[back + 12., top + 2.], [back + 17., 6.6], [back + 22., top + 2.]], 1.1, arm, arm);
            for puff in self.puffs.iter().filter(|puff| puff.age > 0. && puff.age < 0.45) {
                let ink = light.light(0.5).clear((1. - puff.age * 2.2) * puff.strength);
                pen.dot(back + 17. - puff.x * 0.7, 7. + puff.y * 1.1, 1.1, ink);
            }
        }
        for x in [9., 16., 28.] {
            wheel(pen, [back + x, rail], 3.2, self.way, tones);
        }
    }
}

impl Visual for Train {
    fn step(&mut self, sound: &Sound, stage: &Stage) {
        let life = life(sound);
        self.way += stage.passed * stage.choose(62., 26.) * life;
        if sound.hit > 0. {
            for place in 0..3 {
                let speed = 9. + self.random.next() * 8.;
                self.puffs.push(Puff { x: 0., y: 0., speed, age: place as f32 * -0.09, strength: sound.hit });
            }
        }
        for puff in &mut self.puffs {
            puff.age += stage.passed / stage.choose(1.5, 2.4);
            if puff.age > 0. {
                puff.x += stage.passed * (20. + 50. * life);
                puff.y += stage.passed * puff.speed * (1. - puff.age);
            }
        }
        self.puffs.retain(|puff| puff.age < 1.);
        let extra = self.puffs.len().saturating_sub(MOST_PUFFS);
        self.puffs.drain(..extra);
    }

    fn paint(&self, sound: &Sound, stage: &Stage, tones: &Tones, pen: &mut Pen) {
        let (width, rail) = (stage.width, stage.height - 6.);
        self.scenery(stage, tones, rail, pen);
        let front = width - 8.;
        let back = front - if stage.variant == STEAM { 37. } else { 42. };
        let (mut left, mut place) = (back - LONG, 0);
        while left > -LONG {
            let level = sound.band(unit((left + LONG / 2.) / width) * 0.95);
            let top = rail - 26. - level * 4.2;
            let ink = tones.at(wrap(place as f32 * 0.31 + 0.35, 1.01)).dark(0.42);
            let carriage = Carriage { place, left, top, level, ink };
            pen.rect([left + LONG - 4., rail - 8., 8., 1.6], 0., tones.0[0].dark(0.6));
            if stage.variant == FREIGHT {
                freight(pen, &carriage, tones);
            } else {
                car(pen, &carriage, sound, width, tones, stage.variant == STEAM);
            }
            for x in [8., 14., LONG - 18., LONG - 12.] {
                wheel(pen, [left + x, rail], 2.9, self.way, tones);
            }
            left -= LONG;
            place += 1;
        }
        let top = rail - 27. - sound.bass * 1.6;
        let place = [back, front, top, rail];
        if stage.variant == STEAM {
            self.steam_engine(place, sound, tones, pen);
        } else {
            self.engine(place, sound, tones, stage.variant == 0, pen);
        }
        let light = tones.0[0];
        let beam = Paint::across(front, front + 26., light.clear(0.35 + 0.5 * sound.beat), light.clear(0.));
        let points = [
            [front - 1., top + 18.],
            [front + 26., top + 11.],
            [front + 26., top + 31.],
            [front - 1., top + 21.],
        ];
        pen.shape(&points, beam);
    }
}
