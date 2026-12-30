use super::{Ink, Pen, Stage, Tones, Visual};
use std::f32::consts::FRAC_PI_2;
use yncorkit_audio::Sound;

const WIDEST: f32 = 92.;
const SWING: f32 = 1.42;
const MARKS: usize = 10;
const BENDS: usize = 12;

#[derive(Default)]
pub struct Needles;

fn on_dial(center: [f32; 2], radius: f32, level: f32) -> [f32; 2] {
    let angle = -FRAC_PI_2 + (level - 0.5) * SWING;
    [center[0] + angle.cos() * radius, center[1] + angle.sin() * radius]
}

fn dial(middle: f32, width: f32, level: f32, stage: &Stage, tones: &Tones, pen: &mut Pen) {
    let height = stage.height;
    let (left, room) = (middle - width / 2. + 2., width - 4.);
    let radius = (height - 1.).min(room * 0.72);
    let center = [middle, height * 0.12 + radius + 3.];
    let is_light = stage.variant == 2;
    let (top, bottom, ink) = if is_light {
        let paper = tones.0[0];
        (paper.toward(0xfffaf0, 0.7), paper.toward(0xebd7c3, 0.55), Ink::from(0x3c2c2c))
    } else {
        (Ink::from(0x383132), Ink::from(0x232021), Ink::from(0xebe2da))
    };
    pen.fading([left, 3., room, height - 6.], 7., top, bottom);
    let floor = height - 5.;
    let inside = |[x, y]: [f32; 2]| [x.clamp(left + 2., left + room - 2.), y.min(floor)];
    let arc = |from: f32, to: f32| -> Vec<_> {
        let at = |step: usize| from + (to - from) * step as f32 / BENDS as f32;
        (0..=BENDS).map(|step| inside(on_dial(center, radius, at(step)))).collect()
    };
    pen.line(&arc(0., 0.74), 1.6, ink.clear(0.55), ink.clear(0.55));
    let warm = tones.0[if is_light { 2 } else { 1 }];
    pen.line(&arc(0.76, 1.), 3., warm, warm);
    for mark in 0..=MARKS {
        let place = mark as f32 / MARKS as f32;
        let length = if mark % 5 == 0 { 5.5 } else { 3. };
        let ends = [on_dial(center, radius - 1., place), on_dial(center, radius - 1. - length, place)];
        if ends.iter().all(|end| inside(*end) == *end) {
            pen.line(&ends, 1., ink.clear(0.7), ink.clear(0.7));
        }
    }
    let tip = on_dial(center, radius - 2., 0.02 + 0.96 * level.clamp(0., 1.));
    let part = ((floor - tip[1]) / (center[1] - tip[1]).max(1.)).clamp(0., 1.);
    let foot = [tip[0] + (center[0] - tip[0]) * part, floor];
    let needle = if is_light { tones.0[2].toward(0x28141e, 0.35) } else { tones.0[0] };
    pen.line(&[inside(foot), inside(tip)], 1.8, needle, needle);
}

impl Visual for Needles {
    fn step(&mut self, _: &Sound, _: &Stage) {}

    fn paint(&self, sound: &Sound, stage: &Stage, tones: &Tones, pen: &mut Pen) {
        let middle = stage.width / 2.;
        if stage.variant == 1 {
            let width = WIDEST.min(stage.width - 8.);
            return dial(middle, width, sound.left.midpoint(sound.right), stage, tones, pen);
        }
        let width = WIDEST.min((stage.width - 8.) / 2.);
        dial(middle - width / 2. - 2., width, sound.left, stage, tones, pen);
        dial(middle + width / 2. + 2., width, sound.right, stage, tones, pen);
    }
}
