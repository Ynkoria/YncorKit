use crate::taskbar::visuals::kit::{mix, near, part_of, unit};
use crate::taskbar::visuals::shape::Shape;
use crate::taskbar::visuals::{Ink, Paint, Pen, Stage, Tones, Visual};
use yncorkit_audio::{NOTES, Sound};

const MARIMBA: u32 = 1;
const NO_MALLETS: u32 = 2;

#[derive(Default)]
pub struct Xylophone {
    keys: Vec<Key>,
}

#[derive(Clone, Default)]
struct Key {
    ring: f32,
    level: f32,
}

impl Visual for Xylophone {
    fn step(&mut self, sound: &Sound, stage: &Stage) {
        let count = ((stage.width / 17.) as usize).clamp(7, NOTES);
        self.keys.resize(count, Key::default());
        for (place, key) in self.keys.iter_mut().enumerate() {
            let first = place * NOTES / count;
            let last = ((place + 1) * NOTES / count).max(first + 1);
            let level = sound.notes[first..last].iter().copied().fold(0., f32::max);
            if level > key.level + 0.12 {
                key.ring = key.ring.max(level);
            }
            key.level = near(key.level, level, stage.passed, 0.14);
            key.ring *= (-stage.passed / stage.choose(0.26, 0.6)).exp();
        }
    }

    fn paint(&self, _: &Sound, stage: &Stage, tones: &Tones, pen: &mut Pen) {
        let (width, height, count) = (stage.width, stage.height, self.keys.len());
        let (each, middle) = (width / count.max(1) as f32, height * 0.56);
        for side in [-1., 1.] {
            let ends = [[0., middle + side * 11.], [width, middle + side * 5.]];
            pen.trace(&Shape::line_of(&ends), 2.4, tones.0[2].clear(0.6));
        }
        for (place, Key { ring, .. }) in self.keys.iter().enumerate() {
            let part = part_of(place, count);
            let tall = mix(height * 0.82, height * 0.42, part);
            let (x, wide) = ((place as f32 + 0.1) * each, each * 0.8);
            let y = middle - tall / 2. + ring * 2.5;
            let wood = tones.at(part).dark(0.42 - 0.42 * ring);
            if stage.variant == MARIMBA {
                let pipe = [x + wide * 0.25, height * 0.5, wide * 0.5, height * 0.5 * (1. - part * 0.4)];
                pen.rect(pipe, 2., tones.0[2].dark(0.5));
            }
            let shade = Paint::across(x, x + wide, wood.light(0.12), wood.dark(0.2));
            pen.rect([x, y, wide, tall], 3., shade);
            for y in [y + 5., y + tall - 5.] {
                pen.dot(x + wide / 2., y, 1.3, Ink::dark(wood, 1.).clear(0.6));
            }
            if stage.variant != NO_MALLETS && *ring > 0.2 {
                let (x, y) = (x + wide / 2., middle - 6. - (1. - ring) * 16.);
                let strength = unit(ring * 1.6);
                let stick = Shape::line_of(&[[x, y], [x + 13., y - 13.]]);
                pen.trace_round(&stick, 1.6, tones.0[0].clear(strength));
                pen.dot(x, y, 3.6, tones.0[0].light(0.45).clear(strength));
            }
        }
    }
}
