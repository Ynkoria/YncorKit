use super::{Frame, Lap, follow, newest};
use crate::taskbar::visuals::kit::unit;
use crate::taskbar::visuals::random::Random;
use crate::taskbar::visuals::{Ink, Pen, Tones, WHITE};
use yncorkit_audio::Sound;

const FREIGHT: u32 = 1;
const TWO: u32 = 2;
const STEEL: u32 = 0x483a42;
const WHEEL: Ink = Ink { color: [0.086, 0.071, 0.102], alpha: 1. };

#[derive(Debug)]
pub struct Railway {
    random: Random,
    place: f32,
    power: f32,
    wait: f32,
    smoke: Vec<Puff>,
}

#[derive(Debug)]
struct Puff {
    along: f32,
    deep: f32,
    left: f32,
    size: f32,
}

impl Default for Railway {
    fn default() -> Self {
        Self { random: Random::new(4), place: 0.34, power: 0., wait: 0., smoke: Vec::new() }
    }
}

fn trains(variant: u32) -> &'static [f32] {
    if variant == TWO { &[0., 0.5] } else { &[0.] }
}

fn paint_wheels(half: f32, thick: f32, pen: &mut Pen) {
    for part in [-0.62, -0.3, 0.3, 0.62] {
        pen.dot(part * half, thick * 0.03, thick * 0.085, WHEEL);
    }
    pen.rect([-half * 1.1, thick * 0.05, half * 2.2, thick * 0.05], 0., WHEEL);
}

fn paint_engine(half: f32, thick: f32, beat: f32, tones: &Tones, pen: &mut Pen) {
    let ([light, middle, deep], floor) = (tones.0, thick * 0.1);
    let mut block = |[x, y, wide, tall]: [f32; 4], corner: f32, ink: Ink| {
        pen.rect([x, floor + y * thick, wide, tall * thick], corner * thick, ink);
    };
    block([-half * 0.95, 0., half * 0.62, 0.56], 0.05, middle);
    block([-half * 0.45, 0., half * 1.32, 0.36], 0.12, middle);
    block([-half * 1.02, 0.52, half * 0.78, 0.08], 0.03, deep);
    block([half * 0.42, 0.3, thick * 0.13, 0.22], 0., deep);
    block([half * 0.36, 0.48, thick * 0.21, 0.07], 0.02, deep);
    block([-half * 0.8, 0.27, half * 0.34, 0.18], 0.03, light);
    block([-half * 0.1, 0., thick * 0.05, 0.36], 0., light);
    let lamp = floor + thick * 0.2;
    let beam = [[half * 0.9, lamp], [half * 2.1, floor + thick * 0.42], [half * 2.1, floor - thick * 0.1]];
    pen.shape(&beam, light.clear(0.16 + 0.14 * beat));
    pen.dot(half * 0.88, lamp, thick * 0.06, WHITE);
    for part in [-0.55, 0.1, 0.55] {
        pen.dot(part * half, thick * 0.06, thick * 0.12, WHEEL);
        pen.dot(part * half, thick * 0.06, thick * 0.05, light);
    }
}

impl Railway {
    fn paint_car(&self, car: usize, cars: usize, half: f32, sound: &Sound, lap: &Lap, ink: Ink, tones: &Tones, pen: &mut Pen) {
        let (thick, floor) = (lap.rim.thick, lap.rim.thick * 0.1);
        if lap.variant == FREIGHT {
            let ink = tones.at((car as f32 * 0.37) % 1.);
            let side = ink.toward(STEEL, 0.35);
            pen.rect([-half * 0.94, floor, half * 1.88, thick * 0.3], thick * 0.04, side);
            for load in 0..5 {
                let level = sound.band(((car - 1) * 5 + load) as f32 / (cars * 5) as f32 * 0.92);
                let tall = (thick * (0.17 + 0.42 * level)).min(thick * 0.62);
                let x = -half * 0.82 + load as f32 * half * 0.34;
                pen.rect([x, floor + thick * 0.12, half * 0.28, tall], thick * 0.03, ink);
            }
            return pen.rect([-half * 0.94, floor, half * 1.88, thick * 0.17], thick * 0.04, side);
        }
        pen.rect([-half * 0.94, floor, half * 1.88, thick * 0.48], thick * 0.09, ink.toward(STEEL, 0.22));
        pen.rect([-half * 0.86, floor + thick * 0.44, half * 1.72, thick * 0.07], thick * 0.03, ink.light(0.35));
        pen.rect([-half * 0.94, floor + thick * 0.12, half * 1.88, thick * 0.035], 0., ink.light(0.35));
        for pane in 0..3 {
            let level = sound.band(((car - 1) * 3 + pane) as f32 / (cars * 3) as f32 * 0.92);
            let glass = Ink::from(0x2c222c).mix(tones.0[0].light(0.25), unit(level * 1.25));
            let x = -half * 0.78 + pane as f32 * half * 0.54;
            pen.rect([x, floor + thick * 0.2, half * 0.46, thick * 0.19], thick * 0.04, glass);
        }
    }
}

impl Frame for Railway {
    fn step(&mut self, sound: &Sound, lap: &Lap) {
        let (rim, thick, passed) = (lap.rim, lap.rim.thick, lap.passed);
        follow(&mut self.power, sound.power, passed, [0.25, 0.7]);
        let is_playing = !sound.is_quiet();
        let speed = if is_playing { lap.choose(1.3, 0.8) + lap.choose(1.7, 0.7) * self.power } else { 0.2 };
        self.place = (self.place + passed * thick / rim.long * speed).rem_euclid(1.);
        self.wait -= passed;
        if is_playing && (sound.hit > 0. || self.wait < 0.) {
            self.wait = 0.45;
            for ahead in trains(lap.variant) {
                self.smoke.push(Puff {
                    along: (self.place + ahead) * rim.long + thick * 0.39,
                    deep: thick * 0.8,
                    left: 1.,
                    size: (if sound.hit > 0. { 1.4 } else { 0.8 }) + self.random.next() * 0.1,
                });
            }
        }
        for puff in &mut self.smoke {
            puff.left -= passed * 0.75;
            puff.deep = (puff.deep + thick * 0.12 * passed).min(thick * 0.9);
        }
        self.smoke.retain(|puff| puff.left > 0.);
        newest(&mut self.smoke, 40);
    }

    fn paint(&self, sound: &Sound, lap: &Lap, tones: &Tones, pen: &mut Pen) {
        let (rim, thick) = (lap.rim, lap.rim.thick);
        let [light, middle, deep] = tones.0;
        let count = (rim.long / (thick * 0.42)).round() as usize;
        let wood = deep.toward(0x342828, 0.7).clear(0.85);
        for sleeper in 0..count {
            pen.put(rim, sleeper as f32 / count as f32 * rim.long, thick * 0.13, |pen| {
                pen.rect([-thick * 0.06, -thick * 0.1, thick * 0.12, thick * 0.2], 0., wood);
            });
        }
        for deep in [0.08, 0.18] {
            pen.trace(&rim.rail(deep), thick * 0.035, light.toward(0xbeb8ba, 0.6).clear(0.95));
        }
        for puff in &self.smoke {
            let radius = thick * ((0.06 + 0.12 * (1. - puff.left)) * puff.size).min(0.16);
            pen.spot(rim.spot(puff.along, puff.deep - thick * 0.06), radius, light.light(0.65).clear(puff.left * 0.5));
        }
        let (cars, half) = (if lap.variant == FREIGHT { 9 } else if lap.variant == TWO { 5 } else { 7 }, thick * 0.71);
        for (train, ahead) in trains(lap.variant).iter().enumerate() {
            let head = (self.place + ahead) * rim.long;
            let ink = if train == 0 { middle } else { deep };
            for car in (0..=cars).rev() {
                pen.put(rim, head - car as f32 * half * 2.16, thick * 0.2, |pen| {
                    paint_wheels(half, thick, pen);
                    if car == 0 {
                        paint_engine(half, thick, sound.beat, tones, pen);
                    } else {
                        self.paint_car(car, cars, half, sound, lap, ink, tones, pen);
                    }
                });
            }
        }
    }
}
