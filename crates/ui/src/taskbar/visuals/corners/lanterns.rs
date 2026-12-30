use super::tools::bent;
use super::{Figure, Spot};
use crate::taskbar::visuals::kit::{near, unit};
use crate::taskbar::visuals::random::Random;
use crate::taskbar::visuals::shape::Shape;
use crate::taskbar::visuals::{Ink, Pen, Tones, WHITE};
use yncorkit_audio::Sound;

const BULBS: u32 = 1;
const FLAGS: u32 = 2;

#[derive(Debug, Default)]
pub struct Lanterns {
    variant: Option<u32>,
    random: Random,
    lamps: Vec<Lamp>,
    time: Option<f32>,
    bass: f32,
}

#[derive(Debug)]
struct Lamp {
    at: f32,
    turn: f32,
    speed: f32,
    level: f32,
    band: f32,
}

impl Lanterns {
    fn hang(&mut self, spot: &Spot) {
        self.variant = Some(spot.variant);
        self.random = Random::new(spot.seed(71, 1));
        let count = match spot.variant {
            BULBS => 8,
            FLAGS => 9,
            _ => 5,
        };
        let lamp = |place: usize| Lamp {
            at: 0.1 + 0.8 * place as f32 / (count - 1) as f32,
            turn: 0.,
            speed: 0.,
            level: 0.,
            band: (place * 3 % count) as f32 / count as f32 * 0.85 + 0.04,
        };
        self.lamps = (0..count).map(lamp).collect();
    }
}

fn paint_flag(level: f32, wind: f32, ink: Ink, pen: &mut Pen) {
    let tip = [wind, 31. + 6. * level];
    let mut half = Shape::default();
    half.go(-10., 0.).line(0., 0.).bend([wind * 0.5, 18.], tip).close();
    pen.fill(&half, ink.dark(0.3));
    let mut half = Shape::default();
    half.go(0., 0.).line(10., 0.).line(tip[0], tip[1]).bend([wind * 0.5, 18.], [0., 0.]);
    pen.fill(&half, ink.light(0.1 + 0.2 * level));
}

fn paint_bulb(level: f32, rope: Ink, ink: Ink, pen: &mut Pen) {
    pen.oval([0., 18.], [13. + 9. * level; 2], 0., ink.clear(0.1 + 0.16 * level));
    pen.rect([-3.6, 1., 7.2, 8.], 2., rope.dark(0.4));
    let mut glass = Shape::default();
    glass
        .go(-3.4, 9.)
        .curve([-10., 15.], [-8., 25.], [0., 25.5])
        .curve([8., 25.], [10., 15.], [3.4, 9.]);
    pen.fill(&glass, ink.dark(0.5).mix(ink.light(0.5), level));
    let wire = Shape::line_of(&[[-2., 10.], [-1.6, 16.], [1.6, 14.], [2., 10.]]);
    pen.trace_round(&wire, 1.3, WHITE.clear(0.35 + 0.6 * level));
}

fn paint_lantern(lamp: &Lamp, rope: Ink, light: Ink, ink: Ink, pen: &mut Pen) {
    let level = lamp.level;
    pen.oval([0., 27.], [30. + 7. * level; 2], 0., ink.clear(0.07 + 0.1 * level));
    pen.oval([0., 27.], [24. + 4. * level; 2], 0., ink.clear(0.08 + 0.12 * level));
    pen.stick([0., 0.], [0., 9.], 1.6, rope);
    let lit = ink.dark(0.42).mix(ink.light(0.18), unit(0.15 + level * 0.95));
    for (radius, ink) in [(19., lit.dark(0.24)), (13.4, lit), (6.4, lit.light(0.28))] {
        pen.oval([0., 27.], [radius, 16.], 0., ink);
    }
    for y in [8.5, 41.] {
        pen.rect([-8., y, 16., 4.4], 2., rope.dark(0.35));
    }
    for x in [-3., 0., 3.] {
        pen.stick([x, 46.], [x - lamp.turn * 9., 54. + 3. * level], 1.5, light);
    }
}

impl Figure for Lanterns {
    fn step(&mut self, sound: &Sound, spot: &Spot) {
        if self.variant != Some(spot.variant) {
            self.hang(spot);
        }
        let time = self.time.get_or_insert(spot.place());
        *time += spot.passed;
        self.bass = near(self.bass, sound.bass, spot.passed, 0.15);
        for lamp in &mut self.lamps {
            if sound.hit > 0. {
                lamp.speed += (self.random.next() - 0.35) * 4.2 * sound.hit * spot.choose(1., 0.5);
            }
            for _ in 0..2 {
                let wind = (*time * 1.1 + lamp.at * 4.).sin() * 0.7;
                lamp.speed += (-26. * lamp.turn - 1.7 * lamp.speed + wind) * spot.passed / 2.;
                lamp.turn += lamp.speed * spot.passed / 2.;
            }
            lamp.level = near(lamp.level, sound.band(lamp.band), spot.passed, 0.09);
        }
    }

    fn paint(&self, _: &Sound, spot: &Spot, tones: &Tones, pen: &mut Pen) {
        let [light, middle, deep] = tones.0;
        let (sag, rope) = (self.bass * 9., deep.dark(0.35));
        let [from, over, to] = if spot.nook.is_top() {
            [[222., -2.], [108., 132. + sag], [-2., 88.]]
        } else {
            [[208., 92.], [96., 66. - sag], [-2., 206.]]
        };
        if !spot.nook.is_top() {
            pen.stick([208., 0.], [208., 96.], 6., rope.dark(0.3));
            pen.stick([206.5, 4.], [206.5, 94.], 2., rope.light(0.25));
            pen.dot(208., 98., 5., light);
        }
        let mut line = Shape::default();
        line.go(from[0], from[1]).bend(over, to);
        pen.trace_round(&line, 4., rope);
        pen.trace_round(&line, 1.6, middle.light(0.15));
        let (count, time) = (self.lamps.len().max(1), self.time.unwrap_or_default());
        for (place, lamp) in self.lamps.iter().enumerate() {
            let ink = tones.at((place * 2 % count) as f32 / count as f32);
            pen.moved(bent(from, over, to, lamp.at), 0., [1., spot.down()], |pen| {
                pen.moved([0., 0.], lamp.turn, [1., 1.], |pen| match self.variant {
                    Some(FLAGS) => {
                        let wind = (time * 5. + place as f32).sin() * (1. + 5. * lamp.level);
                        paint_flag(lamp.level, wind, ink, pen);
                    }
                    Some(BULBS) => paint_bulb(lamp.level, rope, ink, pen),
                    _ => paint_lantern(lamp, rope, light, ink, pen),
                });
            });
        }
    }
}
