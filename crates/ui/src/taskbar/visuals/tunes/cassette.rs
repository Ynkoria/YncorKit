use crate::taskbar::visuals::kit::{mix, near, part_of};
use crate::taskbar::visuals::shape::Shape;
use crate::taskbar::visuals::{Ink, Pen, Stage, Tones, Visual};
use std::f32::consts::{PI, TAU};
use yncorkit_audio::Sound;

const PLAYER: u32 = 1;
const REELS: u32 = 2;
const HOLE: u32 = 0x1b1819;
const WINDOW: u32 = 0x1d1a1b;

#[derive(Default)]
pub struct Cassette {
    turn: f32,
    level: f32,
}

impl Cassette {
    fn reel(&self, [x, y, radius]: [f32; 3], full: f32, ink: Ink, tones: &Tones, pen: &mut Pen) {
        let tape = mix(radius * 0.5, radius, full);
        pen.dot(x, y, tape, tones.0[2].dark(0.35));
        pen.ring([x, y, tape * 0.86], 1., tones.0[1].clear(0.35));
        pen.dot(x, y, radius * 0.42, ink);
        let hole = Ink::from(HOLE);
        pen.dot(x, y, radius * 0.17, hole);
        let mut teeth = Shape::default();
        for tooth in 0..3 {
            let (sin, cos) = (self.turn + tooth as f32 * TAU / 3.).sin_cos();
            teeth.go(x + cos * radius * 0.2, y + sin * radius * 0.2);
            teeth.line(x + cos * radius * 0.4, y + sin * radius * 0.4);
        }
        pen.trace_round(&teeth, 2.4, hole);
    }

    fn cassette(&self, sound: &Sound, stage: &Stage, place: f32, tones: &Tones, pen: &mut Pen) {
        let (middle, height) = (stage.width / 2., stage.height);
        let wide = (stage.width - 8.).min(100.);
        let x = middle - wide / 2.;
        pen.fading([x, 2., wide, height - 4.], 5., tones.0[1].dark(0.1), tones.0[2].dark(0.25));
        pen.rect([x + 7., 6., wide - 14., height - 19.], 3., tones.0[0].light(0.35));
        pen.rect([x + 7., 10., wide - 14., 3.], 0., tones.0[1].clear(0.8));
        let window = [x + 16., 15., wide - 32., 18.];
        pen.rect(window, 9., Ink::from(WINDOW));
        pen.within(window, |pen| {
            let ink = tones.0[0].light(0.2);
            self.reel([x + 28., 24., 13.], 1. - place, ink, tones, pen);
            self.reel([x + wide - 28., 24., 13.], place, ink, tones, pen);
        });
        let foot = [[24., 2.], [29., 10.], [wide - 29., 10.], [wide - 24., 2.]];
        pen.shape(&foot.map(|[across, up]| [x + across, height - up]), tones.0[2].dark(0.55));
        let count = ((middle - wide / 2. - 8.) / 7.).max(0.) as usize;
        for side in [-1., 1.] {
            let start = middle + side * (wide / 2. + 5.) - if side < 0. { 3. } else { 0. };
            for bar in 0..count {
                let part = bar as f32 / count as f32;
                let tall = 2. + sound.band(part) * (1. - part * 0.5) * height * 0.62;
                let area = [start + side * bar as f32 * 7., (height - tall) / 2., 3., tall];
                pen.rect(area, 1.5, tones.at(part).clear(0.75));
            }
        }
    }

    fn player(&self, sound: &Sound, stage: &Stage, place: f32, tones: &Tones, pen: &mut Pen) {
        let (middle, height) = (stage.width / 2., stage.height);
        let radius = height * 0.45;
        let away = (middle - radius - 4.).min(130.);
        self.reel([middle - away, height / 2., radius], 1. - place, tones.0[0], tones, pen);
        self.reel([middle + away, height / 2., radius], place, tones.0[1], tones, pen);
        let reach = away - radius - 2.;
        let points = (0..=40).map(|step| {
            let part = step as f32 / 40.;
            let arch = (part * PI).sin();
            let wave = (part * 22. - self.turn * 3.).sin() * self.level * 5. * arch;
            [mix(middle - reach, middle + reach, part), height * 0.78 - arch * height * 0.2 + wave]
        });
        pen.trace_round(&Shape::line_of(&points.collect::<Vec<_>>()), 3., tones.0[2].light(0.1));
        pen.rect([middle - 17., 5., 34., 20.], 4., tones.0[1].dark(0.5));
        for bar in 0..4 {
            let level = sound.band(bar as f32 / 4. + 0.05);
            let area = [middle - 12. + bar as f32 * 6.6, 21. - level * 12., 4., level * 12. + 1.];
            pen.rect(area, 1., tones.0[0].clear(0.25 + 0.7 * level));
        }
    }

    fn reels(&self, sound: &Sound, stage: &Stage, tones: &Tones, pen: &mut Pen) {
        let count = stage.count(52., 2);
        let (each, y) = (stage.width / count as f32, stage.height / 2.);
        for place in 0..count {
            let x = (place as f32 + 0.5) * each;
            if place > 0 {
                let ends = [[x - each, y - stage.height * 0.36], [x, y + stage.height * 0.36]];
                pen.trace_round(&Shape::line_of(&ends), 1.3, tones.0[1].clear(0.4));
            }
            let full = 0.2 + 0.8 * sound.band(place as f32 / count as f32 * 0.95);
            let radius = (each * 0.45).min(stage.height * 0.44);
            self.reel([x, y, radius], full, tones.at(part_of(place, count)), tones, pen);
        }
    }
}

impl Visual for Cassette {
    fn step(&mut self, sound: &Sound, stage: &Stage) {
        if sound.power > 0.02 {
            let pace = (1.6 + sound.loudness * 2.2) * stage.choose(1., 0.5);
            self.turn = (self.turn + stage.passed * pace) % (TAU * 100.);
        }
        self.level = near(self.level, sound.loudness, stage.passed, 0.12);
    }

    fn paint(&self, sound: &Sound, stage: &Stage, tones: &Tones, pen: &mut Pen) {
        let place = sound.place.unwrap_or(0.3);
        match stage.variant {
            PLAYER => self.player(sound, stage, place, tones, pen),
            REELS => self.reels(sound, stage, tones, pen),
            _ => self.cassette(sound, stage, place, tones, pen),
        }
    }
}
