use super::tools::{QUARTER, on};
use super::{Figure, Spot};
use crate::taskbar::visuals::kit::{near, unit};
use crate::taskbar::visuals::random::Random;
use crate::taskbar::visuals::{Paint, Pen, Tones};
use std::f32::consts::PI;
use yncorkit_audio::Sound;

const HANGING: u32 = 1;
const NEEDLES: u32 = 2;
const LONGEST: f32 = 230.;

#[derive(Debug, Default)]
pub struct Crystal {
    variant: Option<u32>,
    random: Random,
    gems: Vec<Gem>,
}

#[derive(Debug)]
struct Gem {
    part: f32,
    way: f32,
    x: f32,
    long: f32,
    wide: f32,
    color: f32,
    level: f32,
    glint: f32,
}

impl Crystal {
    fn grow(&mut self, spot: &Spot) {
        self.variant = Some(spot.variant);
        self.random = Random::new(spot.seed(41, 3));
        let random = &mut self.random;
        let count = match spot.variant {
            0 => 11,
            HANGING => 13,
            _ => 24,
        };
        let gem = |place: usize| {
            let part = (place as f32 + 0.5) / count as f32;
            let way = 0.05 + (QUARTER - 0.1) * unit(part + (random.next() - 0.5) * 0.05);
            let long = if spot.variant == HANGING {
                (1. - part).powf(1.15) * 118. + 16.
            } else {
                let arch = if spot.variant == 0 { 18. * (part * PI).sin() } else { 0. };
                62. + 66. * random.next() + arch
            };
            let wide = match spot.variant {
                0 => 13. + 9. * random.next(),
                HANGING => 9.5 + 5. * random.next() * (1. - part),
                _ => 4.4 + 2.6 * random.next(),
            };
            Gem { part, way, x: 6. + part * 206., long, wide, color: random.next(), level: 0., glint: 0. }
        };
        self.gems = (0..count).map(gem).collect();
        self.gems.sort_by(|first, last| last.long.total_cmp(&first.long));
    }
}

impl Gem {
    fn paint(&self, variant: u32, tones: &Tones, pen: &mut Pen) -> [f32; 2] {
        let level = self.level;
        let long = if variant == HANGING { self.long * (0.55 + 0.95 * level) + 6. } else { self.long + level * 96. };
        let (long, wide) = (long.min(LONGEST), self.wide * (1. + 0.2 * level));
        let (way, foot) = if variant == HANGING { (QUARTER, [self.x, -4.]) } else { (self.way, on(-4., self.way)) };
        let (sin, cos) = way.sin_cos();
        let at = |along: f32, side: f32| [foot[0] + cos * along - sin * side, foot[1] + sin * along + cos * side];
        let ink = tones.at(unit(self.color * 0.75 + 0.12));
        let neck = long - wide * if variant == 0 { 1.5 } else { 2.6 };
        let base = if variant == HANGING { 1. } else { 0.62 };
        let (tip, ridge) = (at(long, 0.), at(neck, wide * 0.15));
        let dark = [at(0., -wide * base), at(neck, -wide), tip, ridge, at(0., wide * 0.1)];
        pen.shape(&dark, ink.dark(0.55 - 0.18 * level));
        let paint = Paint::Fade { from: at(0., 0.), to: tip, first: ink.dark(0.4), last: ink.light(0.1 + 0.3 * level) };
        pen.shape(&[at(0., wide * 0.1), ridge, tip, at(neck, wide), at(0., wide * base)], paint);
        if variant != NEEDLES {
            pen.shape(&[ridge, tip, at(neck, wide)], ink.light(0.55).clear(0.55 + 0.35 * level));
            pen.stick(at(8., wide * 0.12), ridge, 1.1, ink.light(0.6).clear(0.55));
        }
        at(long - 2., 0.)
    }
}

impl Figure for Crystal {
    fn step(&mut self, sound: &Sound, spot: &Spot) {
        if self.variant != Some(spot.variant) {
            self.grow(spot);
        }
        for gem in &mut self.gems {
            gem.level = near(gem.level, sound.band(0.03 + gem.part * 0.88), spot.passed, 0.1);
            gem.glint = (gem.glint - spot.passed * 1.5).max(0.);
        }
        if sound.hit > 0. {
            for _ in 0..3 {
                let place = (self.random.next() * self.gems.len() as f32) as usize;
                if let Some(gem) = self.gems.get_mut(place) {
                    gem.glint = sound.hit;
                }
            }
        }
    }

    fn paint(&self, _: &Sound, spot: &Spot, tones: &Tones, pen: &mut Pen) {
        let mut glints = Vec::new();
        for gem in &self.gems {
            let tip = gem.paint(self.variant.unwrap_or(spot.variant), tones, pen);
            if gem.glint > 0. {
                glints.push((tip, gem.glint));
            }
        }
        for (tip, glint) in glints {
            pen.sparkle(tip, 17. * glint, tones.0[0].light(0.6));
        }
    }
}
