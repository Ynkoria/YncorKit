use crate::taskbar::visuals::kit::wide;
use crate::taskbar::visuals::shape::Shape;
use crate::taskbar::visuals::{Ink, Pen, Stage, Tones, Visual, WHITE};
use std::f32::consts::TAU;
use yncorkit_audio::Sound;

const TURN: f32 = 84.;
const LAYERS: usize = 4;
const BRAIDED: u32 = 1;
const BEADED: u32 = 2;

#[derive(Default)]
pub struct Helix {
    turn: f32,
}

struct Strand<'a> {
    turn: f32,
    count: usize,
    sound: &'a Sound,
    size: [f32; 2],
}

impl Strand<'_> {
    fn at(&self, strand: usize, x: f32) -> [f32; 2] {
        let [width, height] = self.size;
        let swing = height * (0.2 + 0.25 * wide(self.sound, x / width * 0.94));
        let (sin, cos) = (x * TAU / TURN - self.turn + strand as f32 * TAU / self.count as f32).sin_cos();
        [height / 2. + sin * swing, cos]
    }

    fn ink(&self, strand: usize, tones: &Tones) -> Ink {
        tones.0[if self.count == 3 { strand } else { strand * 2 }]
    }

    fn beads(&self, x: f32, level: f32, tones: &Tones, pen: &mut Pen) {
        let mut beads = [0, 1].map(|strand| (self.at(strand, x), strand));
        beads.sort_by(|(first, _), (second, _)| first[1].total_cmp(&second[1]));
        for ([y, depth], strand) in beads {
            let ink = self.ink(strand, tones);
            let shade = ink.dark(0.6).mix(ink.light(0.2), depth * 0.5 + 0.5);
            pen.dot(x, y, 2.1 + 1.1 * depth + level * 0.9, shade);
        }
    }

    fn step(&self, x: f32, level: f32, tones: &Tones, pen: &mut Pen) {
        let [first, last] = [0, 1].map(|strand| self.at(strand, x)[0]);
        let middle = f32::midpoint(first, last);
        let strength = 0.13 + 0.87 * level;
        for (end, ink) in [(first, tones.0[0].light(0.2 * level)), (last, tones.0[2])] {
            pen.rect([x - 1., end.min(middle), 2., (end - middle).abs()], 0., ink.clear(strength));
        }
    }
}

impl Visual for Helix {
    fn step(&mut self, sound: &Sound, stage: &Stage) {
        self.turn = (self.turn + stage.pace() * sound.power * 6.5) % (TAU * 100.);
    }

    fn paint(&self, sound: &Sound, stage: &Stage, tones: &Tones, pen: &mut Pen) {
        let width = stage.width;
        let count = if stage.variant == BRAIDED { 3 } else { 2 };
        let strand = Strand { turn: self.turn, count, sound, size: [width, stage.height] };
        if stage.variant != BRAIDED {
            let steps = stage.count(if stage.variant == BEADED { 7. } else { 8.4 }, 8);
            for step in 0..steps {
                let x = (step as f32 + 0.5) * width / steps as f32;
                let level = wide(sound, x / width * 0.94);
                if stage.variant == BEADED {
                    strand.beads(x, level, tones, pen);
                } else {
                    strand.step(x, level, tones, pen);
                }
            }
        }
        if stage.variant == BEADED {
            return;
        }
        let steps = (width / 3.5).ceil() as usize;
        let step = width / steps as f32;
        let layer_of = |depth: f32| (((depth + 1.) * 2.) as usize).min(LAYERS - 1);
        let ways: Vec<Vec<([f32; 2], usize)>> = (0..count)
            .map(|line| {
                let at = |place: usize| {
                    let x = place as f32 * step;
                    ([x, strand.at(line, x)[0]], layer_of(strand.at(line, x + step / 2.)[1]))
                };
                (0..=steps).map(at).collect()
            })
            .collect();
        for layer in 0..LAYERS {
            for (line, way) in ways.iter().enumerate() {
                let (mut shape, mut is_on) = (Shape::default(), false);
                for pair in way.windows(2) {
                    let [(from, its_layer), (to, _)] = [pair[0], pair[1]];
                    if its_layer != layer {
                        is_on = false;
                        continue;
                    }
                    if !is_on {
                        shape.go(from[0], from[1]);
                    }
                    is_on = true;
                    shape.line(to[0], to[1]);
                }
                let part = layer as f32 / (LAYERS - 1) as f32;
                let ink = strand.ink(line, tones).dark(0.62 * (1. - part));
                pen.trace_round(&shape, 1.8 + 2.4 * part, ink);
                if layer == LAYERS - 1 {
                    pen.trace_round(&shape, 1., WHITE.clear(0.55));
                }
            }
        }
    }
}
