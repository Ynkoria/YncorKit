use super::tools::{QUARTER, Waves, on};
use super::{Figure, Spot};
use crate::taskbar::visuals::kit::{near, unit};
use crate::taskbar::visuals::shape::Shape;
use crate::taskbar::visuals::{Ink, Pen, Tones};
use yncorkit_audio::Sound;

const PLANETS: usize = 5;
const TRAIL: usize = 6;
const COMETS: u32 = 1;
const SUN_ALONE: u32 = 2;

#[derive(Debug, Default)]
pub struct Orbit {
    turns: Option<[f32; PLANETS]>,
    levels: [f32; PLANETS],
    time: f32,
    waves: Waves,
}

fn arc(radius: f32, from: f32, to: f32) -> Shape {
    let mut shape = Shape::default();
    shape.arc([0., 0.], [radius, radius], 0., [from, to]);
    shape
}

impl Orbit {
    fn paint_planet(&self, planet: usize, turn: f32, is_comet: bool, tones: &Tones, pen: &mut Pen) {
        let radius = 78. + planet as f32 * 34.;
        let (level, ink) = (self.levels[planet], tones.at(0.15 + planet as f32 * 0.2));
        let is_back = planet % 2 == 1;
        let (part, way) = if is_back { (1. - turn, 1.) } else { (turn, -1.) };
        let angle = -0.16 + part * (QUARTER + 0.32);
        pen.trace(&arc(radius, 0., QUARTER), 1.3, ink.clear(0.34));
        let long = if is_comet { 0.62 } else { 0.26 } * (0.5 + level);
        let thick = if is_comet { 6.5 } else { 3.6 };
        for piece in 0..TRAIL {
            let at = |piece: usize| angle + way * long * piece as f32 / TRAIL as f32;
            let fade = 1. - piece as f32 / TRAIL as f32;
            let width = thick * (1. - piece as f32 / 7.);
            pen.trace(&arc(radius, at(piece), at(piece + 1)), width, ink.clear(fade * 0.75));
        }
        let ([x, y], size) = (on(radius, angle), if is_comet { 4.5 } else { 6.5 } + level * 8.5);
        let [across, down] = on(size * 0.24, angle);
        pen.dot(x, y, size, ink.dark(0.5));
        pen.dot(x - across, y - down, size * 0.76, ink);
        pen.dot(x - across * 1.9, y - down * 1.9, size * 0.3, ink.light(0.5));
        if !is_comet && planet == 3 {
            let mut ring = Shape::default();
            ring.oval([x, y], [size * 1.75, size * 0.5], angle + 0.9);
            pen.trace(&ring, 2., ink.light(0.35));
        }
    }

    fn paint_sun(&self, sound: &Sound, is_alone: bool, tones: &Tones, pen: &mut Pen) {
        let (big, flames, reach) = if is_alone { (1.75, 15, 66.) } else { (1., 9, 26.) };
        for flame in 0..flames {
            let part = flame as f32 / flames as f32;
            let angle = (flame as f32 + 0.5) / flames as f32 * QUARTER + (self.time + flame as f32).sin() * 0.02;
            let level = sound.band(part * 0.9);
            let (far, half) = ((46. + level * reach) * big, QUARTER / flames as f32 * 0.36);
            let tip = on(far, angle + (self.time * 2. + flame as f32).sin() * 0.05);
            let foot = on(34. * big, angle - half);
            let mut shape = Shape::default();
            shape
                .go(foot[0], foot[1])
                .bend(on(far * 0.8, angle - half * 0.5), tip)
                .bend(on(far * 0.8, angle + half * 0.5), on(34. * big, angle + half))
                .close();
            pen.fill(&shape, tones.at(0.1 + level * 0.45).clear(0.88));
        }
        let [light, middle, _] = tones.0;
        let disks: [(f32, Ink); 3] = [
            (37. + sound.bass * 4., middle),
            (30. + sound.bass * 4., light),
            (20. + sound.bass * 3., light.light(0.45)),
        ];
        for (radius, ink) in disks {
            pen.dot(0., 0., radius * big, ink);
        }
    }
}

impl Figure for Orbit {
    fn step(&mut self, sound: &Sound, spot: &Spot) {
        let start = |planet: usize| (planet as f32 * 0.37 + spot.place() * 0.21) % 1.;
        let turns = self.turns.get_or_insert_with(|| std::array::from_fn(start));
        self.time += spot.passed * 0.5;
        for (planet, (turn, level)) in turns.iter_mut().zip(&mut self.levels).enumerate() {
            let speed = 0.15 - 0.022 * planet as f32;
            *turn = (*turn + spot.passed * speed * (0.5 + sound.power * 1.3)) % 1.;
            *level = near(*level, sound.band(0.06 + planet as f32 * 0.19), spot.passed, 0.12);
        }
        self.waves.step(sound, spot, 0.85);
    }

    fn paint(&self, sound: &Sound, spot: &Spot, tones: &Tones, pen: &mut Pen) {
        for wave in &self.waves.0 {
            let ink = tones.0[0].clear(0.5 * wave.force * unit(1. - wave.age));
            pen.trace(&arc(46. + wave.age * 185., 0., QUARTER), 2.5, ink);
        }
        let is_alone = spot.variant == SUN_ALONE;
        for (planet, turn) in self.turns.iter().flatten().enumerate().filter(|_| !is_alone) {
            self.paint_planet(planet, *turn, spot.variant == COMETS, tones, pen);
        }
        self.paint_sun(sound, is_alone, tones, pen);
    }
}
