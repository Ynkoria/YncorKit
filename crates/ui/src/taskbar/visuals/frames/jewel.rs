use super::{Frame, Lap, Rim, newest};
use crate::taskbar::visuals::kit::{near, unit};
use crate::taskbar::visuals::shape::Shape;
use crate::taskbar::visuals::{Ink, Paint, Pen, Tones};
use std::f32::consts::{FRAC_PI_2, PI};
use yncorkit_audio::Sound;

const FINE: u32 = 1;
const STONES: u32 = 2;
const RAYS: usize = 9;
const REACH: [f32; 5] = [1.5, 1.25, 1., 0.8, 0.75];

#[derive(Debug, Default)]
pub struct Jewel {
    lights: Vec<(f32, f32)>,
    levels: [f32; RAYS],
}

fn paint_band(rim: &Rim, [outer, inner]: [f32; 2], [first, last]: [Ink; 2], pen: &mut Pen) {
    let (width, height) = (rim.width, rim.height);
    let (outer, inner) = (outer * rim.thick, inner * rim.thick);
    let far = [width - outer, height - outer, width - inner, height - inner];
    let sides = [
        ([[outer, outer], [far[0], outer], [far[2], inner], [inner, inner]], [[0., outer], [0., inner]]),
        ([[far[0], outer], [far[0], far[1]], [far[2], far[3]], [far[2], inner]], [[far[0], 0.], [far[2], 0.]]),
        ([[outer, far[1]], [far[0], far[1]], [far[2], far[3]], [inner, far[3]]], [[0., far[1]], [0., far[3]]]),
        ([[outer, outer], [outer, far[1]], [inner, far[3]], [inner, inner]], [[outer, 0.], [inner, 0.]]),
    ];
    for (points, [from, to]) in sides {
        pen.shape(&points, Paint::Fade { from, to, first, last });
    }
}

fn paint_line(rim: &Rim, deep: f32, ink: Ink, pen: &mut Pen) {
    let (from, deep, width) = (rim.thick * 2.75, rim.thick * deep, rim.thick * 0.035);
    let (right, bottom) = (rim.width - from, rim.height - from);
    if right <= from || bottom <= from {
        return;
    }
    for y in [deep, rim.height - deep] {
        pen.trace(&Shape::line_of(&[[from, y], [right, y]]), width, ink);
    }
    for x in [deep, rim.width - deep] {
        pen.trace(&Shape::line_of(&[[x, from], [x, bottom]]), width, ink);
    }
}

impl Jewel {
    fn paint_light(&self, rim: &Rim, along: f32, force: f32, deep: f32, ink: Ink, pen: &mut Pen) {
        let thick = rim.thick;
        let steps = rim.steps(along - thick * 2.6, along + thick * 2.6, thick * 0.4);
        for (width, alpha, cut) in [(0.2, 0.22, 0.), (0.09, 0.6, 0.18), (0.045, 1., 0.3)] {
            let skip = (steps.len() as f32 * cut).round() as usize;
            let line = rim.line(&steps[skip..steps.len() - skip], |_| thick * deep);
            pen.trace_round(&line, thick * width, ink.light(0.45).clear(alpha * force));
        }
    }

    fn paint_fan(&self, thick: f32, beat: f32, tones: &Tones, pen: &mut Pen) {
        let (bright, dark) = (tones.0[0].light(0.35), tones.0[2].toward(0x28161a, 0.4));
        for ray in 0..RAYS {
            let way = (ray as f32 + 0.5) / RAYS as f32 * FRAC_PI_2;
            let (half, near) = (FRAC_PI_2 / RAYS as f32 * 0.36, ray.min(RAYS - 1 - ray));
            let most = 0.97 * thick / way.cos().min(way.sin());
            let long = 0.62 + 0.13 * (4 - near) as f32 + REACH[near] * self.levels[near * 2];
            let long = (thick * long).min(most * 0.94);
            let at = |turn: f32, far: f32| [(way + turn).cos() * far, (way + turn).sin() * far];
            let foot = thick * 0.34;
            let points = [at(-half, foot), at(-half, long), at(0., most.min(long * 1.08)), at(half, long), at(half, foot)];
            pen.shape(&points, if ray % 2 == 1 { tones.0[1] } else { bright });
        }
        let mut hub = Shape::default();
        hub.go(0., 0.).arc([0., 0.], [thick * 0.34; 2], 0., [0., FRAC_PI_2]).close();
        pen.fill(&hub, dark);
        let mut edge = Shape::default();
        edge.arc([0., 0.], [thick * 0.33; 2], 0., [0., FRAC_PI_2]);
        pen.trace(&edge, thick * 0.04, bright);
        pen.dot(thick * 0.15, thick * 0.15, thick * (0.07 + 0.03 * beat), bright.light(0.3 * beat));
    }
}

fn paint_stone(radius: f32, bright: Ink, tones: &Tones, pen: &mut Pen) {
    let corners = [[-radius, 0.], [0., -radius], [radius, 0.], [0., radius]];
    let inks = [bright.light(0.5), tones.0[0], tones.0[2], tones.0[1]];
    for (place, ink) in inks.into_iter().enumerate() {
        pen.shape(&[corners[place], corners[(place + 1) % 4], [0., 0.]], ink);
    }
}

impl Frame for Jewel {
    fn step(&mut self, sound: &Sound, lap: &Lap) {
        if sound.hit > 0. && self.lights.last().is_none_or(|(age, _)| *age > 0.12) {
            self.lights.push((0., sound.hit));
        }
        self.lights.iter_mut().for_each(|light| light.0 += lap.passed / lap.choose(1.9, 3.4));
        self.lights.retain(|light| light.0 < 1.1);
        newest(&mut self.lights, 5);
        for (place, level) in self.levels.iter_mut().enumerate() {
            *level = near(*level, sound.band(place as f32 / RAYS as f32), lap.passed, lap.choose(0.09, 0.5));
        }
    }

    fn paint(&self, sound: &Sound, lap: &Lap, tones: &Tones, pen: &mut Pen) {
        let (rim, thick) = (lap.rim, lap.rim.thick);
        let [light, middle, deep] = tones.0;
        let (bright, dark) = (light.light(0.35), deep.toward(0x28161a, 0.4));
        if lap.variant == FINE {
            paint_band(rim, [0., 0.07], [middle, deep], pen);
        } else {
            paint_band(rim, [0., 0.1], [dark, middle], pen);
            paint_band(rim, [0.1, 0.17], [bright, middle], pen);
            paint_band(rim, [0.17, 0.24], [deep, dark], pen);
        }
        paint_line(rim, 0.42, middle.clear(0.95), pen);
        if lap.variant == 0 {
            paint_line(rim, 0.52, middle.clear(0.95), pen);
        }
        for (age, force) in &self.lights {
            let force = unit(force * 1.1) * (PI * unit(*age)).sin();
            let line = if lap.variant == FINE { 0.1 } else { 0.13 };
            for side in [1., -1.] {
                self.paint_light(rim, rim.from_below(*age, side), force, line, bright, pen);
            }
        }
        if lap.variant == STONES {
            let count = (rim.long / (thick * 3.4) / 4.).round() as usize * 4;
            for stone in 0..count {
                let along = (stone as f32 + 0.5) / count as f32 * rim.long;
                if rim.is_corner(along) {
                    continue;
                }
                let radius = thick * (0.12 + 0.13 * sound.band(rim.height_of(along) * 0.92));
                pen.put(rim, along, thick * 0.42, |pen| paint_stone(radius, bright, tones, pen));
            }
        }
        for (at, grow) in rim.each_corner() {
            pen.moved(at, 0., grow, |pen| self.paint_fan(thick, sound.beat, tones, pen));
        }
    }
}
