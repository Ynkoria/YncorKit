use super::{Frame, Lap, Rim};
use crate::taskbar::visuals::kit::{mix, near};
use crate::taskbar::visuals::shape::Shape;
use crate::taskbar::visuals::{Pen, Tones};
use std::f32::consts::{PI, TAU};
use yncorkit_audio::Sound;

const FROM_CORNERS: u32 = 1;
const TICKING: u32 = 2;
const SIZES: [f32; 5] = [0.3, 0.46, 0.24, 0.4, 0.34];
const MOST: usize = 900;

#[derive(Debug, Default)]
pub struct Clockwork {
    key: Option<[u32; 4]>,
    gears: Vec<Gear>,
    turn: f32,
    wanted: f32,
    shown: f32,
}

#[derive(Debug)]
struct Gear {
    at: [f32; 2],
    radius: f32,
    way: f32,
    from_corner: usize,
    place: usize,
}

fn lay(rim: &Rim) -> Vec<Gear> {
    let (thick, half) = (rim.thick, rim.thick / 2.);
    let (right, bottom) = (rim.width - half, rim.height - half);
    let corners = [[half, half], [right, half], [right, bottom], [half, bottom]];
    let mut gears = Vec::new();
    for (edge, from) in corners.into_iter().enumerate() {
        let to = corners[(edge + 1) % 4];
        let long = (to[0] - from[0]).hypot(to[1] - from[1]);
        let (mut sizes, mut whole) = (Vec::new(), 0.94);
        while (whole < long / thick || sizes.len() % 2 == 0) && sizes.len() < MOST {
            let size = SIZES[(sizes.len() + edge) % 5];
            sizes.push(size);
            whole += 2. * size;
        }
        gears.push(Gear { at: from, radius: 0.47 * thick, way: 1., from_corner: 0, place: edge });
        let fit = (long - 0.94 * thick).max(0.) / ((whole - 0.94) * thick);
        let mut along = 0.47 * thick;
        for (place, size) in sizes.iter().enumerate() {
            let radius = size * thick * fit;
            along += radius;
            let part = along / long.max(1.);
            gears.push(Gear {
                at: [mix(from[0], to[0], part), mix(from[1], to[1], part)],
                radius,
                way: if place % 2 == 1 { 1. } else { -1. },
                from_corner: (place + 1).min(sizes.len() - place),
                place,
            });
            along += radius;
        }
    }
    gears
}

impl Gear {
    fn paint(&self, turn: f32, thick: f32, beat: f32, tones: &Tones, pen: &mut Pen) {
        let teeth = ((self.radius / thick * 26.).round() as usize).max(6);
        let (outer, inner) = (self.radius * 1.03, self.radius * 1.03 - thick * 0.075);
        let shift = if self.way < 0. { PI / teeth as f32 } else { 0. };
        let turn = self.way * turn * thick * 0.4 / self.radius.max(1.) + shift;
        let is_big = self.from_corner == 0;
        let part = if is_big { 0. } else { 0.25 + 0.75 * ((self.place * 7) % 5) as f32 / 4. };
        let ink = tones.at(part).toward(0x2e2022, if self.way < 0. { 0.3 } else { 0.08 });
        let mut body = Shape::default();
        let each = TAU / teeth as f32;
        let corners = (0..teeth).flat_map(|tooth| {
            [(inner, -0.5), (inner, -0.27), (outer, -0.16), (outer, 0.16), (inner, 0.27)].map(|(radius, part)| {
                let (sin, cos) = ((tooth as f32 + part) * each).sin_cos();
                [cos * radius, sin * radius]
            })
        });
        body.points(&corners.collect::<Vec<_>>()).close();
        if self.radius > thick * 0.3 {
            let holes = if self.radius > thick * 0.42 { 5 } else { 4 };
            let (far, close) = (self.radius * 0.66, self.radius * 0.28);
            for hole in 0..holes {
                let (middle, half) = (hole as f32 / holes as f32 * TAU, TAU / holes as f32 * 0.5 - 0.2);
                let (sin, cos) = (middle - half).sin_cos();
                body.go(cos * far, sin * far)
                    .arc([0., 0.], [far, far], 0., [middle - half, middle + half])
                    .arc([0., 0.], [close, close], 0., [middle + half * 0.6, middle - half * 0.6])
                    .close();
            }
        }
        pen.moved(self.at, turn, [1., 1.], |pen| {
            pen.fill_apart(&body, ink);
            pen.ring([0., 0., self.radius * 0.78], thick * 0.025, ink.light(0.4).clear(0.55));
            let grown = if is_big { beat * thick * 0.05 } else { 0. };
            pen.oval([0., 0.], [self.radius * 0.14 + grown; 2], 0., tones.0[0].light(0.3));
        });
    }
}

impl Frame for Clockwork {
    fn step(&mut self, sound: &Sound, lap: &Lap) {
        if self.key != Some(lap.key()) {
            self.key = Some(lap.key());
            self.gears = lay(lap.rim);
        }
        let ticks = lap.variant == TICKING;
        if !ticks {
            let idle = if sound.is_quiet() { 0. } else { 0.25 };
            self.turn += lap.passed * 2. * (lap.choose(0.3, 0.12) * idle + lap.choose(1.1, 0.3) * sound.power);
        }
        if sound.hit > 0. {
            self.wanted += if ticks { 0.42 } else { lap.choose(0.16, 0.05) };
        }
        self.shown = near(self.shown, self.wanted, lap.passed, 0.07);
    }

    fn paint(&self, sound: &Sound, lap: &Lap, tones: &Tones, pen: &mut Pen) {
        let thick = lap.rim.thick;
        let mut most = usize::MAX;
        if lap.variant == FROM_CORNERS {
            most = 3 + (6. * sound.power).round() as usize;
            pen.trace(&lap.rim.rail(0.5), thick * 0.05, tones.0[1].clear(0.7));
        }
        for gear in self.gears.iter().filter(|gear| gear.from_corner <= most) {
            if pen.sees(gear.at, gear.radius * 1.1) {
                gear.paint(self.turn + self.shown, thick, sound.beat, tones, pen);
            }
        }
    }
}
