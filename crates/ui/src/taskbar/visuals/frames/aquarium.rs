use super::{Frame, Lap, newest};
use crate::taskbar::visuals::random::Random;
use crate::taskbar::visuals::shape::Shape;
use crate::taskbar::visuals::{Ink, Paint, Pen, Tones, WHITE};
use yncorkit_audio::Sound;

const BUBBLY: u32 = 1;
const ONLY_WEED: u32 = 2;
const EYE: u32 = 0x160f18;

#[derive(Debug, Default)]
pub struct Aquarium {
    key: Option<[u32; 4]>,
    random: Random,
    weeds: Vec<[f32; 3]>,
    fish: Vec<Fish>,
    bubbles: Vec<Bubble>,
    time: f32,
}

#[derive(Debug)]
struct Fish {
    place: f32,
    deep: f32,
    size: f32,
    color: f32,
}

#[derive(Debug)]
struct Bubble {
    is_right: bool,
    deep: f32,
    y: f32,
    size: f32,
    sway: f32,
}

impl Aquarium {
    fn fill(&mut self, lap: &Lap) {
        self.key = Some(lap.key());
        let (rim, mut random) = (lap.rim, Random::new(12));
        let weeds = (rim.width / (rim.thick * 0.4)).round() as usize;
        let weed = |place: usize| {
            [(place as f32 + random.next() * 0.8) * rim.thick * 0.4, 0.45 + 0.5 * random.next(), random.next()]
        };
        self.weeds = (0..weeds).map(weed).collect();
        let count = if lap.variant == 0 { ((rim.long / (rim.thick * 24.)).round() as usize).max(5) } else { 0 };
        let fish = |place: usize| Fish {
            place: place as f32 / count as f32 + random.next() * 0.05,
            deep: 0.4 + 0.22 * random.next(),
            size: 0.75 + 0.4 * random.next(),
            color: random.next(),
        };
        self.fish = (0..count).map(fish).collect();
        self.bubbles.clear();
        self.random = random;
    }

    fn wave(&self, sound: &Sound, lap: &Lap, [deep, tall, speed]: [f32; 3]) -> Vec<[f32; 2]> {
        let (width, thick) = (lap.rim.width, lap.rim.thick);
        let count = (width / (thick * 0.5)).ceil() as usize;
        let point = |step: usize| {
            let x = (step as f32 * thick * 0.5).min(width);
            let (along, level) = (x / thick, sound.band(x / width * 0.95));
            let slow = (along * 0.7 + self.time * speed).sin();
            let quick = 0.7 * level * (along * 1.7 - self.time * speed * 1.4).sin();
            [x, thick * (deep + tall * (slow + quick))]
        };
        (0..=count).map(point).collect()
    }

    fn paint_water(&self, sound: &Sound, lap: &Lap, tones: &Tones, pen: &mut Pen) {
        let (width, height, thick) = (lap.rim.width, lap.rim.height, lap.rim.thick);
        let [light, middle, last] = tones.0;
        let deep = last.toward(0x0e1830, 0.35);
        for (left, first, last) in [(0., 0.62, 0.), (width - thick, 0., 0.62)] {
            let paint = Paint::across(left, left + thick, deep.clear(first), deep.clear(last));
            pen.rect([left, thick * 0.4, thick, height - thick * 0.4], 0., paint);
        }
        pen.fading([0., height - thick, width, thick], 0., deep.clear(0.), deep.clear(0.7));
        let waves = [([0.62, 0.12, 1.7], last.clear(0.5)), ([0.4, 0.13, 2.3], middle.clear(0.72))];
        for (place, (wave, ink)) in waves.into_iter().enumerate() {
            let points = self.wave(sound, lap, wave);
            let mut water = Shape::default();
            water.go(0., 0.).smooth(&points).line(width, 0.).close();
            pen.fill(&water, ink);
            if place == 1 {
                let mut edge = Shape::default();
                edge.smooth(&points);
                pen.trace(&edge, thick * 0.055, light.light(0.4).clear(0.95));
            }
        }
    }

    fn paint_ground(&self, sound: &Sound, lap: &Lap, tones: &Tones, pen: &mut Pen) {
        let (width, height, thick) = (lap.rim.width, lap.rim.height, lap.rim.thick);
        for [x, tall, color] in &self.weeds {
            let tall = tall * thick * (0.5 + 0.55 * sound.band(x / width * 0.95));
            let lean = thick * 0.34 * (0.35 + sound.bass) * (self.time * 1.6 + x / thick * 0.5 + color).sin();
            let mut weed = Shape::default();
            weed.go(x - thick * 0.07, height)
                .curve([x - thick * 0.16, height - tall * 0.4], [x + lean * 0.2, height - tall * 0.6], [x + lean, height - tall])
                .curve([x + lean * 0.5 + thick * 0.12, height - tall * 0.5], [*x, height - tall * 0.4], [x + thick * 0.09, height])
                .close();
            pen.fill(&weed, tones.at(0.4 + 0.6 * color).toward(0x103228, 0.3).clear(0.95));
        }
        let steps = (width / thick).ceil() as usize + 1;
        let sand: Vec<_> = (0..=steps)
            .map(|step| [step as f32 * thick, height - thick * (0.17 + 0.06 * (step as f32 * 0.9).sin())])
            .collect();
        let mut ground = Shape::default();
        ground.go(0., height).smooth(&sand).line(width + thick, height).close();
        pen.fill(&ground, tones.0[0].toward(0xc4a078, 0.35));
    }

    fn paint_fish(&self, fish: &Fish, lap: &Lap, tones: &Tones, pen: &mut Pen) {
        let size = lap.rim.thick * 0.34 * fish.size;
        let flap = (self.time * 7. + fish.color * 9.).sin() * 0.35;
        let ink = tones.at(fish.color * 0.55);
        pen.put(lap.rim, fish.place * lap.rim.long, fish.deep * lap.rim.thick, |pen| {
            pen.moved([0., 0.], 0., [size, size], |pen| {
                let tail = [[-0.75, 0.], [-1.35, 0.42 + flap * 0.5], [-1.15, 0.], [-1.35, flap * 0.5 - 0.42]];
                pen.shape(&tail, ink.mix(tones.0[2], 0.35));
                let mut body = Shape::default();
                body.go(1., 0.).bend([0.2, 0.72], [-0.85, 0.]).bend([0.2, -0.72], [1., 0.]);
                pen.fill(&body, ink);
                let mut stripe = Shape::default();
                stripe.go(0.25, 0.36).bend([-0.02, 0.], [0.25, -0.36]).bend([0.2, 0.], [0.25, 0.36]);
                pen.fill(&stripe, WHITE.clear(0.4));
                pen.oval([0.58, 0.08], [0.13; 2], 0., WHITE);
                pen.oval([0.61, 0.08], [0.07; 2], 0., Ink::from(EYE));
            });
        });
    }
}

impl Frame for Aquarium {
    fn step(&mut self, sound: &Sound, lap: &Lap) {
        if self.key != Some(lap.key()) {
            self.fill(lap);
        }
        let (passed, thick) = (lap.passed, lap.rim.thick);
        self.time += passed * (0.6 + 1.6 * sound.bass);
        let most = match lap.variant {
            BUBBLY => 34.,
            ONLY_WEED => 3.,
            _ => 12.,
        };
        let rate = most * (0.15 + sound.treble * 1.6) * lap.choose(1., 0.5);
        if !sound.is_quiet() && self.random.next() < rate * passed {
            self.bubbles.push(Bubble {
                is_right: self.random.next() >= 0.5,
                deep: 0.18 + 0.6 * self.random.next(),
                y: lap.rim.height - thick * 0.5,
                size: 0.05 + 0.1 * self.random.next(),
                sway: self.random.next() * 6.,
            });
        }
        for bubble in &mut self.bubbles {
            bubble.y -= passed * thick * (1.6 + bubble.size * 14.);
            bubble.sway += passed * 3.;
        }
        self.bubbles.retain(|bubble| bubble.y > thick * 0.45);
        newest(&mut self.bubbles, 160);
        for fish in &mut self.fish {
            fish.place += passed * (0.006 + 0.02 * sound.power) * fish.size * lap.choose(1., 0.6);
            fish.place %= 1.;
        }
    }

    fn paint(&self, sound: &Sound, lap: &Lap, tones: &Tones, pen: &mut Pen) {
        let (width, thick, light) = (lap.rim.width, lap.rim.thick, tones.0[0]);
        self.paint_water(sound, lap, tones, pen);
        self.paint_ground(sound, lap, tones, pen);
        for bubble in &self.bubbles {
            let x = thick * (bubble.deep + 0.09 * bubble.sway.sin()).clamp(bubble.size, 1. - bubble.size);
            let (x, radius) = (if bubble.is_right { width - x } else { x }, thick * bubble.size);
            pen.dot(x, bubble.y, radius, light.clear(0.22));
            pen.ring([x, bubble.y, radius], thick * 0.028, light.light(0.45).clear(0.9));
            pen.dot(x - radius * 0.3, bubble.y - radius * 0.35, radius * 0.22, WHITE);
        }
        for fish in &self.fish {
            self.paint_fish(fish, lap, tones, pen);
        }
    }
}
