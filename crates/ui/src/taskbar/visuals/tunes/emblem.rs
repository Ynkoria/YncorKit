use crate::taskbar::visuals::kit::near;
use crate::taskbar::visuals::{Ink, Pen, Stage, Tones, Visual, WHITE};
use yncorkit_audio::Sound;

const SCALE: f32 = 0.077;
const BESIDE: u32 = 1;
const IN_A_ROW: u32 = 2;
const DEEP: usize = 3;
const FACES: [(usize, &[[f32; 2]]); 19] = [
    (0, &[[-123., -281.], [0., -150.], [0., -87.], [-139., -237.]]),
    (1, &[[-244., -281.], [-123., -281.], [-139., -237.]]),
    (2, &[[-244., -281.], [-139., -237.], [0., -87.], [-50., -73.]]),
    (0, &[[-50., -73.], [0., -87.], [0., -36.]]),
    (3, &[[0., -87.], [49., -74.], [49., 0.], [0., -36.]]),
    (1, &[[122., -281.], [244., -281.], [140., -237.]]),
    (0, &[[122., -281.], [140., -237.], [0., -87.], [0., -150.]]),
    (3, &[[244., -281.], [140., -237.], [0., -87.], [49., -74.]]),
    (0, &[[-202., -147.], [-157., -67.], [-157., 153.], [-202., 236.]]),
    (3, &[[-157., -67.], [-116., 13.], [-116., 175.], [-157., 153.]]),
    (3, &[[-157., 153.], [-116., 175.], [-202., 236.]]),
    (1, &[[-202., -147.], [119., 75.], [158., 151.], [-157., -67.]]),
    (3, &[[-157., -67.], [158., 151.], [202., 236.], [-116., 13.]]),
    (1, &[[115., -87.], [202., -147.], [165., -79.]]),
    (0, &[[115., -87.], [165., -79.], [158., 151.], [119., 75.]]),
    (3, &[[165., -79.], [202., -147.], [202., 236.], [158., 151.]]),
    (0, &[[-50., 87.], [0., 178.], [0., 280.], [-50., 231.]]),
    (2, &[[-50., 87.], [49., 155.], [0., 178.]]),
    (3, &[[0., 178.], [49., 155.], [49., 231.], [0., 280.]]),
];

#[derive(Default)]
pub struct Emblem {
    levels: [f32; FACES.len()],
    open: f32,
    time: f32,
}

struct Put {
    x: f32,
    scale: f32,
    open: f32,
    strength: f32,
    away: f32,
}

fn center(face: &[[f32; 2]]) -> [f32; 2] {
    let sum = face.iter().fold([0.; 2], |[x, y], spot| [x + spot[0], y + spot[1]]);
    sum.map(|side| side / face.len() as f32)
}

impl Emblem {
    fn put(&self, put: &Put, y: f32, tones: &Tones, pen: &mut Pen) {
        let Put { x, scale, open, strength, away } = *put;
        let [first, second, third] = tones.0;
        let shades = [second, first.light(0.15), third.dark(0.15), third.dark(0.68)];
        for ((shade, face), level) in FACES.iter().zip(self.levels) {
            let [across, down] = center(face);
            let shift = [across * (open * 0.55 + away), down * open * 0.13];
            let (bright, part): (Ink, f32) = if *shade == DEEP { (second, 0.5) } else { (WHITE, 0.42) };
            let points = face.iter().map(|spot| [x + (spot[0] + shift[0]) * scale, y + (spot[1] + shift[1]) * scale]);
            let ink = shades[*shade].mix(bright, part * level).clear(strength);
            pen.shape(&points.collect::<Vec<_>>(), ink);
        }
    }

    fn pieces(&self, sound: &Sound, stage: &Stage, tones: &Tones, pen: &mut Pen) {
        let (middle, count) = (stage.width / 2., ((stage.width / 22.) as usize).min(44));
        for place in 0..count {
            let side = if place % 2 == 1 { 1. } else { -1. };
            let part = ((place / 2) as f32 + 0.5) / (count as f32 / 2.);
            let level = sound.band(part * 0.92);
            let (_, face) = FACES[place * 5 % FACES.len()];
            let [across, down] = center(face);
            let x = middle + side * (30. + part * (middle - 34.));
            let sway = (self.time * 0.8 + place as f32 * 2.4).sin() * stage.height * 0.24;
            let (y, size) = (stage.height / 2. + sway * (0.35 + level), 0.05 + 0.07 * level);
            let points = face.iter().map(|spot| [x + (spot[0] - across) * size, y + (spot[1] - down) * size]);
            pen.shape(&points.collect::<Vec<_>>(), tones.at(part).clear(0.18 + 0.75 * level));
        }
    }
}

impl Visual for Emblem {
    fn step(&mut self, sound: &Sound, stage: &Stage) {
        let wanted = sound.beat * 0.7 + sound.bass * 0.45;
        self.open = near(self.open, wanted, stage.passed, stage.choose(0.07, 0.4));
        self.time += stage.passed * stage.choose(1., 0.4);
        for (place, level) in self.levels.iter_mut().enumerate() {
            let band = (place * 7 % FACES.len()) as f32 / FACES.len() as f32 * 0.92;
            *level = near(*level, sound.band(band), stage.passed, 0.1);
        }
    }

    fn paint(&self, sound: &Sound, stage: &Stage, tones: &Tones, pen: &mut Pen) {
        let (width, y) = (stage.width, stage.height / 2.);
        let whole = Put { x: width / 2., scale: SCALE, open: self.open * 0.5, strength: 1., away: 0. };
        match stage.variant {
            IN_A_ROW => {
                let count = ((width / 72.) as usize).clamp(1, 15);
                for place in 0..count {
                    let away = (place as f32 - (count as f32 - 1.) / 2.).abs() / (count as f32 / 2.).max(1.);
                    let put = Put {
                        x: width * (place as f32 + 0.5) / count as f32,
                        scale: SCALE * (1. - 0.34 * away),
                        open: self.open * 0.35,
                        strength: 1. - 0.5 * away,
                        away: 0.,
                    };
                    self.put(&put, y, tones, pen);
                }
            }
            BESIDE => {
                self.pieces(sound, stage, tones, pen);
                self.put(&whole, y, tones, pen);
            }
            _ => {
                let reach = self.open * (width / 300.).min(4.);
                for ring in [3., 2., 1.] {
                    let strength = 0.13 + 0.05 * (3. - ring);
                    self.put(&Put { strength, away: reach * 1.3 * ring, ..whole }, y, tones, pen);
                }
                self.put(&Put { away: reach * 0.35, ..whole }, y, tones, pen);
            }
        }
    }
}
