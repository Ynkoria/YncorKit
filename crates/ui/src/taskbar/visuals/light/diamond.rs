use crate::taskbar::visuals::kit::{mix, unit, wide};
use crate::taskbar::visuals::shape::Shape;
use crate::taskbar::visuals::{Paint, Pen, Stage, Tones, Visual, WHITE};
use yncorkit_audio::Sound;

const RAYS: usize = 7;
const FROM_RIGHT: u32 = 1;
const BOTH_WAYS: u32 = 2;
const FACETS: [([usize; 3], f32); 8] = [
    ([0, 4, 5], 0.34),
    ([0, 5, 7], 0.16),
    ([7, 5, 6], 0.5),
    ([7, 6, 1], 0.24),
    ([1, 6, 2], 0.1),
    ([4, 5, 3], 0.2),
    ([5, 6, 3], 0.36),
    ([6, 2, 3], 0.06),
];

#[derive(Default)]
pub struct Diamond {
    sparks: Vec<[f32; 2]>,
}

fn fan(sound: &Sound, stage: &Stage, tones: &Tones, [middle, radius, way]: [f32; 3], pen: &mut Pen) {
    let (start, y) = (middle + way * radius * 0.5, stage.height * 0.5);
    let far = if way > 0. { stage.width } else { 0. };
    let long = (far - start).abs();
    let (spread, tall) = ((long * 0.5).min(120.), (stage.height - 6.) / RAYS as f32);
    for ray in 0..RAYS {
        let part = ray as f32 / RAYS as f32;
        let level = wide(sound, 0.02 + part * 0.88).sqrt();
        let ink = tones.at(ray as f32 / (RAYS - 1) as f32);
        let (top, bend_at) = (3. + ray as f32 * tall, start + way * spread);
        let end = start + way * ((0.3 + level * 1.05).min(1.15) * long).max(26.);
        let first = y - 8. + part * 16.;
        let last = first + 16. / RAYS as f32;
        let over = |from: f32, to: f32| [start + way * spread * 0.6, mix(from, to, 0.72)];
        let low = top + tall - 0.8;
        let mut shape = Shape::default();
        shape.go(start, first).bend(over(first, top), [bend_at, top]).line(far, top).line(far, low);
        shape.line(bend_at, low).bend(over(last, top + tall), [start, last]).close();
        pen.fill(&shape, Paint::across(start, end, ink.light(0.12).clear(0.3 + 0.7 * level), ink.clear(0.)));
    }
}

impl Diamond {
    fn stone(&self, sound: &Sound, stage: &Stage, tones: &Tones, pen: &mut Pen) {
        let (width, height, is_double) = (stage.width, stage.height, stage.variant == BOTH_WAYS);
        let middle = if is_double { width / 2. } else { (width * 0.2).max(46.) };
        let radius = height * 0.5 - 4.;
        let light = tones.0[0].light(0.7);
        let power = 0.3 + 0.7 * unit(sound.loudness * 1.1);
        fan(sound, stage, tones, [middle, radius, 1.], pen);
        if is_double {
            fan(sound, stage, tones, [middle, radius, -1.], pen);
        }
        let (from, to) = (height * 0.66, [middle - radius * 0.52, height * 0.52]);
        if !is_double {
            for (grown, strength) in [(3.4, 0.12), (1., 1.)] {
                let half = (1.6 + sound.beat * 2.) * grown / 2.;
                let points =
                    [[0., from - half], [to[0], to[1] - half], [to[0], to[1] + half], [0., from + half]];
                let inks = [0.35, 1.].map(|part| light.clear(strength * power * part));
                pen.shape(&points, Paint::across(0., to[0], inks[0], inks[1]));
            }
        }
        let waist = height * 0.36;
        let corners = [
            [middle - radius * 0.62, 5.],
            [middle + radius * 0.62, 5.],
            [middle + radius * 1.12, waist],
            [middle, height - 3.],
            [middle - radius * 1.12, waist],
            [middle - radius * 0.42, waist],
            [middle + radius * 0.42, waist],
            [middle, 5.],
        ];
        pen.shape(&corners[..5], tones.0[1].toward(0x1e1a24, 0.7).clear(0.95));
        for (place, (facet, strength)) in FACETS.iter().enumerate() {
            let ink = tones.at(place as f32 / 7.).light(0.35);
            let strength = (strength + 0.1) * (0.55 + 0.75 * power);
            pen.shape(&facet.map(|corner| corners[corner]), ink.clear(strength));
        }
        pen.trace(&Shape::of(&corners[..5]), 1.3, light.clear(0.5 + 0.45 * power));
        if !is_double {
            for [age, strength] in &self.sparks {
                let ink = WHITE.clear(strength * (1. - age * 0.4));
                pen.dot(age * to[0], mix(from, to[1], *age), 2.4, ink);
            }
        }
    }
}

impl Visual for Diamond {
    fn step(&mut self, sound: &Sound, stage: &Stage) {
        if sound.hit > 0. {
            self.sparks.push([0., sound.hit]);
        }
        for spark in &mut self.sparks {
            spark[0] += stage.passed / stage.choose(0.34, 0.8);
        }
        self.sparks.retain(|spark| spark[0] < 1.);
    }

    fn paint(&self, sound: &Sound, stage: &Stage, tones: &Tones, pen: &mut Pen) {
        let (from, grow) = if stage.variant == FROM_RIGHT { (stage.width, -1.) } else { (0., 1.) };
        pen.moved([from, 0.], 0., [grow, 1.], |pen| self.stone(sound, stage, tones, pen));
    }
}
