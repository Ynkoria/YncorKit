use super::tools::{QUARTER, Waves, halfway, on};
use super::{Figure, Spot};
use crate::taskbar::visuals::kit::near;
use crate::taskbar::visuals::random::Random;
use crate::taskbar::visuals::shape::Shape;
use crate::taskbar::visuals::{Pen, Tones, WHITE};
use yncorkit_audio::Sound;

const THREADS: usize = 8;
const RINGS: usize = 8;
const LONGEST: f32 = 218.;
const BARE: u32 = 1;
const SPIDER: u32 = 2;

#[derive(Debug, Default)]
pub struct Web {
    lengths: Option<[f32; THREADS]>,
    waves: Waves,
    time: f32,
    drop: f32,
    beat: f32,
}

fn way(thread: usize) -> f32 {
    0.035 + (QUARTER - 0.07) * thread as f32 / 7.
}

impl Web {
    fn paint_rings(&self, lengths: &[f32; THREADS], sound: &Sound, spot: &Spot, tones: &Tones, pen: &mut Pen) {
        for ring in 0..RINGS {
            let part = ring as f32 / 8.;
            let far = 0.17 + 0.118 * ring as f32;
            let (level, wave) = (sound.band(part * 0.86), self.waves.near(far, 0.13));
            let knot = |thread: usize| on(lengths[thread] * far, way(thread));
            let mut line = Shape::default();
            let first = knot(0);
            line.go(first[0], first[1]);
            for thread in 0..THREADS - 1 {
                let (from, to) = (knot(thread), knot(thread + 1));
                let shake = (self.time + thread as f32 * 2.1 + ring as f32 * 1.3).sin() * level * far * 13.;
                let pull = 0.84 + shake / (lengths[thread] * far);
                line.bend(halfway(from, to).map(|side| side * pull), to);
            }
            let ink = tones.at(part).mix(WHITE, 0.25 + 0.4 * wave).clear(0.5 + 0.5 * level.max(wave));
            pen.trace_round(&line, 1.1 + 1.3 * wave + 0.5 * level, ink);
            if spot.variant == BARE {
                continue;
            }
            for thread in (0..THREADS).filter(|thread| (thread * 3 + ring * 5) % 4 < 2) {
                let level = sound.band(0.35 + ((thread * 5 + ring * 3) % 11) as f32 / 11. * 0.6);
                let [x, y] = knot(thread);
                pen.dot(x, y, 3.4 + 4.6 * level, tones.at(part).clear(0.22));
                pen.dot(x, y, 1.7 + 2. * level, tones.0[0].light(0.5));
            }
        }
    }

    fn paint_spider(&self, spot: &Spot, tones: &Tones, pen: &mut Pen) {
        let down = spot.down();
        let from = if spot.nook.is_top() { [128., 62.] } else { [112., 150.] };
        let y = from[1] + down * (46. + 46. * self.drop);
        let x = from[0] + (self.time * 0.09).sin() * 4.;
        pen.stick(from, [x, y], 1.2, tones.0[0].clear(0.9));
        for (side, leg) in [-1., 1.].into_iter().flat_map(|side| (0..4).map(move |leg| (side, leg))) {
            let (high, long) = ((leg as f32 - 1.5) * 5., 15. + self.beat * 5.);
            let mut shape = Shape::default();
            shape
                .go(x, y + high * 0.4)
                .line(x + side * long * 0.62, y + high * 1.3 - down * 6.)
                .line(x + side * long, y + high * 2.1 + down * (2. + self.beat * 3.));
            pen.trace_round(&shape, 2.2, tones.0[2].dark(0.25));
        }
        pen.dot(x, y - down * 2., 8.5, tones.0[2].dark(0.15));
        pen.dot(x, y - down * 4., 4., tones.0[1]);
        pen.dot(x, y + down * 8., 5.5, tones.0[2].dark(0.3));
        for side in [-2.2, 2.2] {
            pen.dot(x + side, y + down * 9., 1.5, WHITE);
        }
    }
}

impl Figure for Web {
    fn step(&mut self, sound: &Sound, spot: &Spot) {
        self.lengths.get_or_insert_with(|| {
            let mut random = Random::new(spot.seed(5, 1));
            std::array::from_fn(|_| LONGEST * (0.84 + 0.16 * random.next()))
        });
        self.waves.step(sound, spot, 1.1);
        self.time += spot.passed * spot.choose(25., 9.);
        self.drop = near(self.drop, sound.bass, spot.passed, 0.35);
        self.beat = near(self.beat, sound.beat, spot.passed, 0.05);
    }

    fn paint(&self, sound: &Sound, spot: &Spot, tones: &Tones, pen: &mut Pen) {
        let Some(lengths) = &self.lengths else {
            return;
        };
        for (thread, long) in lengths.iter().enumerate() {
            pen.stick([0., 0.], on(*long, way(thread)), 1.3, tones.0[0].clear(0.75));
        }
        self.paint_rings(lengths, sound, spot, tones, pen);
        if spot.variant == SPIDER {
            self.paint_spider(spot, tones, pen);
        }
    }
}
