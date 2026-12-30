use super::{Frame, Lap, follow, newest};
use crate::taskbar::visuals::kit::unit;
use crate::taskbar::visuals::random::Random;
use crate::taskbar::visuals::shape::Shape;
use crate::taskbar::visuals::{Ink, Pen, Tones, WHITE};
use std::f32::consts::PI;
use yncorkit_audio::Sound;

const TWO: u32 = 1;
const SHORT: u32 = 2;
const PIECES: usize = 8;

#[derive(Debug)]
pub struct Dragon {
    random: Random,
    place: f32,
    power: f32,
    wave: f32,
    mouth: f32,
    sparks: Vec<Spark>,
}

#[derive(Debug)]
struct Spark {
    along: f32,
    deep: f32,
    speed: [f32; 2],
    left: f32,
    size: f32,
}

struct Body {
    head: f32,
    long: f32,
    thick: f32,
    wave: f32,
}

impl Default for Dragon {
    fn default() -> Self {
        Self { random: Random::new(9), place: 0.3, power: 0., wave: 0., mouth: 0., sparks: Vec::new() }
    }
}

impl Body {
    fn middle(&self, part: f32) -> f32 {
        self.thick * (0.52 + 0.14 * (part * self.long / self.thick * 0.85 - self.wave).sin() * unit(part * 9.))
    }

    fn half(&self, part: f32) -> f32 {
        let tail = if part > 0.93 { (1. - part) / 0.07 } else { 1. };
        self.thick * (0.06 + 0.2 * (PI * unit(part * 1.02 + 0.12)).sin().max(0.).powf(0.6)) * (1. - part * 0.55) * tail
    }
}

fn heads(variant: u32) -> &'static [f32] {
    if variant == TWO { &[0., 0.5] } else { &[0.] }
}

impl Dragon {
    fn paint_body(&self, body: &Body, [first, last]: [Ink; 2], sound: &Sound, lap: &Lap, tones: &Tones, pen: &mut Pen) {
        let (rim, thick, light) = (lap.rim, body.thick, tones.0[0]);
        let count = (body.long / thick * 4.).round() as usize;
        let part = |step: usize| step as f32 / count as f32;
        let steps: Vec<_> = (0..=count).map(|step| body.head - part(step) * body.long).collect();
        let spikes = (count as f32 / 4.6).round() as usize;
        for spike in 1..spikes {
            let part = spike as f32 / spikes as f32;
            let (along, level) = (body.head - part * body.long, sound.band(part * 0.92));
            let foot = body.middle(part) + body.half(part) * 0.7;
            let tip = (foot + thick * (0.09 + 0.26 * level) * (1. - part * 0.5)).min(thick * 0.98);
            let points =
                [(0.28, foot), (-0.36, tip), (-0.28, foot)].map(|(ahead, deep)| rim.spot(along + thick * ahead, deep));
            pen.shape(&points, light.light(0.1));
        }
        for (part, back) in [0.17, 0.5].into_iter().flat_map(|part| [0., 0.045].map(|back| (part, back))) {
            let swing = (self.wave * 1.5 + part * 20.).sin() * if back > 0. { -0.13 } else { 0.13 };
            let (along, foot) = (body.head - (part + back) * body.long, body.middle(part + back));
            let leg = [(0., foot), (-0.22, foot - thick * 0.24), (swing, thick * 0.14), (swing + 0.2, thick * 0.1)];
            let points = leg.map(|(ahead, deep)| rim.spot(along + thick * ahead, deep.max(thick * 0.06)));
            let ink = first.mix(last, if back > 0. { 0.8 } else { 0.45 });
            pen.trace_round(&Shape::line_of(&points), thick * 0.13, ink);
        }
        for piece in (0..PIECES).rev() {
            let from = piece * count / PIECES;
            let to = ((piece + 1) * count / PIECES + usize::from(piece < PIECES - 1)).min(count);
            let edge = |side: f32| move |step: usize| body.middle(part(from + step)) + side * body.half(part(from + step));
            let shape = rim.ribbon(&steps[from..=to], edge(-1.), edge(1.));
            pen.fill(&shape, first.mix(last, piece as f32 / (PIECES - 1) as f32));
        }
        let belly = |side: f32| move |step: usize| body.middle(part(step + 1)) - body.half(part(step + 1)) * side;
        pen.fill(&rim.ribbon(&steps[1..count - 2], belly(0.95), belly(0.35)), light.clear(0.55));
        for step in (6..count.saturating_sub(8)).step_by(7) {
            let (middle, half) = (body.middle(part(step)), body.half(part(step)));
            let scale = [
                rim.spot(steps[step], middle - half * 0.9),
                rim.spot(steps[step] - thick * 0.1, middle + half * 0.55),
            ];
            pen.trace(&Shape::line_of(&scale), thick * 0.03, last.toward(0x120c16, 0.45).clear(0.55));
        }
    }

    fn paint_head(&self, [first, last]: [Ink; 2], light: Ink, pen: &mut Pen) {
        let horn = light.light(0.15);
        pen.shape(&[[-0.02, 0.16], [-0.62, 0.4], [-0.28, 0.12]], horn);
        pen.shape(&[[0.14, 0.15], [-0.3, 0.45], [-0.08, 0.12]], horn);
        pen.moved([0.02, -0.08], -(0.1 + 0.42 * self.mouth) * 0.75, [1., 1.], |pen| {
            let jaw = [[-0.2, 0.02], [0.2, 0.03], [0.62, 0.02], [0.66, -0.04], [0.3, -0.13], [-0.1, -0.14]];
            pen.shape(&jaw, first.mix(last, 0.55));
        });
        let mut skull = Shape::default();
        skull
            .go(-0.34, -0.18)
            .bend([-0.36, 0.2], [0.02, 0.24])
            .bend([0.26, 0.24], [0.4, 0.12])
            .bend([0.62, 0.16], [0.78, 0.05])
            .bend([0.82, -0.04], [0.7, -0.06])
            .line(0.12, -0.08)
            .bend([-0.05, -0.2], [-0.34, -0.18]);
        pen.fill(&skull, first);
        for x in [0.3, 0.46, 0.6] {
            pen.shape(&[[x, -0.06], [x + 0.08, -0.06], [x + 0.05, -0.13]], WHITE);
        }
        pen.oval([0.16, 0.09], [0.085, 0.06], 0.35, light.light(0.6));
        pen.oval([0.18, 0.09], [0.034; 2], 0., Ink::from(0x1a1016));
        pen.oval([0.68, 0.04], [0.028; 2], 0., last);
        let mut whisker = Shape::default();
        whisker.go(0.66, 0.05).bend([0.7, 0.34], [0.36 + 0.06 * self.wave.sin(), 0.36]);
        pen.trace_round(&whisker, 0.035, light.clear(0.9));
    }
}

impl Frame for Dragon {
    fn step(&mut self, sound: &Sound, lap: &Lap) {
        let (passed, thick) = (lap.passed, lap.rim.thick);
        follow(&mut self.power, sound.power, passed, [0.25, 0.7]);
        let speed = lap.choose(2.2, 1.2) + lap.choose(3.6, 0.9) * self.power;
        let faster = if lap.variant == SHORT { 1.6 } else { 1. };
        self.place = (self.place + passed * thick / lap.rim.long * speed * faster).rem_euclid(1.);
        self.wave += passed * lap.choose(1.9, 1.1) * (0.5 + self.power);
        self.mouth = sound.beat.max(self.mouth * (-passed / 0.25).exp());
        if sound.hit > 0. {
            for (head, _) in heads(lap.variant).iter().flat_map(|head| (0..10).map(move |spark| (head, spark))) {
                self.sparks.push(Spark {
                    along: (self.place + head) * lap.rim.long + thick * 1.15,
                    deep: thick * 0.5,
                    speed: [thick * (3. + 4. * self.random.next()), (self.random.next() - 0.5) * thick * 1.1],
                    left: 1.,
                    size: 0.05 + 0.06 * self.random.next(),
                });
            }
        }
        for spark in &mut self.sparks {
            spark.left -= passed * 1.5;
            spark.along += spark.speed[0] * passed;
            spark.speed[0] *= (-passed * 1.5).exp();
            spark.deep = (spark.deep + spark.speed[1] * passed).clamp(thick * 0.08, thick * 0.92);
        }
        self.sparks.retain(|spark| spark.left > 0.);
        newest(&mut self.sparks, 90);
    }

    fn paint(&self, sound: &Sound, lap: &Lap, tones: &Tones, pen: &mut Pen) {
        let (rim, thick) = (lap.rim, lap.rim.thick);
        for spark in &self.sparks {
            let ink = tones.at((1. - spark.left) * 0.6).clear(spark.left);
            pen.spot(rim.spot(spark.along, spark.deep), thick * spark.size * (1.4 - spark.left * 0.5), ink);
        }
        let (part, most) = match lap.variant {
            0 => (0.46, 44.),
            TWO => (0.38, 34.),
            _ => (0.2, 20.),
        };
        let [light, middle, deep] = tones.0;
        for (place, ahead) in heads(lap.variant).iter().enumerate() {
            let head = (self.place + ahead) * rim.long;
            let body = Body { head, long: (rim.long * part).min(thick * most), thick, wave: self.wave };
            let inks = if place == 0 { [middle, deep] } else { [deep, middle] };
            self.paint_body(&body, inks, sound, lap, tones, pen);
            pen.put(rim, head, thick * 0.52, |pen| {
                pen.moved([0., 0.], 0., [thick, thick], |pen| self.paint_head(inks, light, pen));
            });
        }
    }
}
