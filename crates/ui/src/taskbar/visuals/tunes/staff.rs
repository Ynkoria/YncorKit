use crate::taskbar::visuals::kit::{near, unit};
use crate::taskbar::visuals::shape::Shape;
use crate::taskbar::visuals::{Pen, Stage, Tones, Visual};
use std::collections::VecDeque;
use yncorkit_audio::{NOTES, Sound};

const LOWEST: usize = 12;
const MOST: usize = 130;
const BOUND: u32 = 1;
const TRAILS: u32 = 2;

#[derive(Default)]
pub struct Staff {
    notes: VecDeque<Written>,
    rest: f32,
    last: usize,
    level: f32,
}

struct Written {
    way: f32,
    note: usize,
    level: f32,
    is_bound: bool,
}

struct Head {
    x: f32,
    y: f32,
    up: f32,
}

impl Head {
    fn new(note: &Written, stage: &Stage) -> Self {
        let height = (note.note - LOWEST) as f32 / (NOTES - 1 - LOWEST) as f32;
        let y = stage.height - 6. - height * (stage.height - 13.);
        Self { x: stage.width - 14. - note.way, y, up: if y > stage.height / 2. { -1. } else { 1. } }
    }

    fn stem(&self) -> [f32; 2] {
        [self.x - self.up * 3.9, self.y + self.up * 17.]
    }
}

impl Visual for Staff {
    fn step(&mut self, sound: &Sound, stage: &Stage) {
        self.rest -= stage.passed;
        let way = stage.passed * stage.choose(38., 22.);
        self.notes.iter_mut().for_each(|note| note.way += way);
        self.notes.retain(|note| note.way < stage.width + 20.);
        let (mut found, mut level) = (None, 0.34);
        for (note, heard) in sound.notes.iter().enumerate().skip(LOWEST) {
            if *heard > level {
                (found, level) = (Some(note), *heard);
            }
        }
        if let Some(note) = found.filter(|_| self.rest <= 0.)
            && (note != self.last || sound.hit > 0. || level > self.level + 0.12)
        {
            let is_bound = self.notes.back().is_some_and(|last| last.way < 26.);
            self.notes.push_back(Written { way: 0., note, level, is_bound });
            (self.rest, self.last) = (stage.choose(0.26, 0.5), note);
            if self.notes.len() > MOST {
                self.notes.pop_front();
            }
        }
        self.level = near(self.level, level, stage.passed, 0.1);
    }

    fn paint(&self, _: &Sound, stage: &Stage, tones: &Tones, pen: &mut Pen) {
        let (width, top) = (stage.width, stage.height / 2. - 15.5);
        let faint = tones.0[1].clear(0.32);
        for line in 0..5 {
            pen.rect([0., top + line as f32 * 7.5, width, 1.2], 0., faint);
        }
        for bar in 1..(width / 140.).ceil() as usize {
            pen.rect([width - bar as f32 * 140., top, 1.2, 31.], 0., faint);
        }
        for (place, note) in self.notes.iter().enumerate() {
            let (head, next) = (Head::new(note, stage), self.notes.get(place + 1));
            let Head { x, y, up } = head;
            let ink = tones.at(unit((note.note - LOWEST) as f32 / 34.));
            let strength = unit(x / 40.) * unit(note.way / 8. + 0.3);
            if stage.variant == TRAILS {
                let end = next.map_or(width - 12., |next| width - 17. - next.way);
                pen.rect([x, y - 2.6, (end - x).clamp(5., 60.), 5.2], 2.6, ink.clear(strength * 0.9));
                continue;
            }
            pen.oval([x, y], [4.6, 3.3], -0.35, ink.light(0.15).clear(strength));
            let [stem, tip] = head.stem();
            let ink = ink.clear(strength);
            pen.rect([stem - 0.75, y.min(tip), 1.5, (tip - y).abs()], 0.7, ink);
            let bound = next.filter(|next| stage.variant == BOUND && next.is_bound);
            if let Some(next) = bound.map(|next| Head::new(next, stage)) {
                if next.up == up {
                    let [end, end_tip] = next.stem();
                    let thick = up * 3.4;
                    pen.shape(&[[stem, tip], [end, end_tip], [end, end_tip - thick], [stem, tip - thick]], ink);
                }
            } else if note.level > 0.7 {
                pen.trace_round(&Shape::line_of(&[[stem, tip], [stem + 5., tip - up * 6.]]), 2., ink);
            }
        }
    }
}
