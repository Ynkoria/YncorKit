use serde::{Deserialize, Serialize};
use std::time::{Duration, Instant};
use gpui::Window;
use crate::style::Motion;

const TOTAL: Duration = Duration::from_millis(320);
const FIRST_SLICE: f32 = 0.06;
const SLICE_TIME: f32 = 0.46;
const TURN: f32 = -1.1;

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Opening {
    #[default]
    Bloom,
    Burst,
    Turn,
    Zoom,
    Fade,
}

impl Opening {
    pub const ALL: [Self; 5] = [Self::Bloom, Self::Burst, Self::Turn, Self::Zoom, Self::Fade];

    pub fn name(self) -> &'static str {
        match self {
            Self::Bloom => "bloom",
            Self::Burst => "burst",
            Self::Turn => "turn",
            Self::Zoom => "zoom",
            Self::Fade => "fade",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Part {
    pub reach: f32,
    pub turn: f32,
    pub strength: f32,
}

impl Part {
    pub const OPEN: Self = Self { reach: 1., turn: 0., strength: 1. };
}

#[derive(Clone, Copy, Debug)]
pub struct Moment {
    opening: Opening,
    passed: f32,
}

impl Moment {
    pub const OPEN: Self = Self { opening: Opening::Bloom, passed: 1. };

    pub fn of(opening: Opening, motion: Motion, started: Instant, window: &Window) -> Self {
        let total = motion.time(TOTAL).as_secs_f32();
        let passed = started.elapsed().as_secs_f32();
        if passed >= total {
            return Self { opening, passed: 1. };
        }
        window.request_animation_frame();
        Self { opening, passed: passed / total }
    }

    pub fn is_over(self) -> bool {
        self.passed >= 1.
    }

    pub fn slice(self, slice: usize, count: usize) -> Part {
        if self.is_over() {
            return Part::OPEN;
        }
        let whole = ease(self.passed);
        match self.opening {
            Opening::Bloom => {
                let wait = (1. - FIRST_SLICE - SLICE_TIME) / count.saturating_sub(1).max(1) as f32;
                let own = (self.passed - FIRST_SLICE - wait * slice as f32) / SLICE_TIME;
                grown(own.clamp(0., 1.))
            }
            Opening::Burst => grown(((self.passed - FIRST_SLICE) / (1. - FIRST_SLICE)).max(0.)),
            Opening::Turn => {
                Part { reach: 0.5 + 0.5 * whole, turn: TURN * (1. - whole), strength: whole }
            }
            Opening::Zoom | Opening::Fade => Part { strength: whole, ..Part::OPEN },
        }
    }

    pub fn zoom(self) -> f32 {
        match self.opening {
            Opening::Zoom => 0.72 + 0.28 * ease(self.passed),
            _ => 1.,
        }
    }

    pub fn center(self) -> Part {
        let whole = ease(self.passed);
        match self.opening {
            Opening::Zoom | Opening::Fade => Part { strength: whole, ..Part::OPEN },
            _ => Part { reach: 0.8 + 0.2 * ease((self.passed * 3.).min(1.)), ..Part::OPEN },
        }
    }

    pub fn ring(self) -> Part {
        let whole = ease(self.passed);
        match self.opening {
            Opening::Bloom | Opening::Burst => {
                Part { reach: 0.42 + 0.58 * whole, turn: 0., strength: (self.passed * 4.).min(1.) }
            }
            _ => Part { strength: whole, ..Part::OPEN },
        }
    }
}

fn grown(passed: f32) -> Part {
    let reach = ease(passed);
    Part { reach, turn: 0., strength: (reach * 1.6).min(1.) }
}

fn ease(passed: f32) -> f32 {
    1. - (1. - passed).powi(3)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at(opening: Opening, passed: f32) -> Moment {
        Moment { opening, passed }
    }

    #[test]
    fn the_logo_is_there_before_the_slices_which_open_in_order() {
        let first = at(Opening::Bloom, 0.);
        assert_eq!(first.center().strength, 1.);
        assert!((0..8).all(|slice| first.slice(slice, 8).reach == 0.));
        let middle = at(Opening::Bloom, 0.4);
        let reach: Vec<_> = (0..8).map(|slice| middle.slice(slice, 8).reach).collect();
        assert!(reach.is_sorted_by(|earlier, later| earlier >= later));
        assert!(reach[0] > 0.9 && reach[7] == 0.);
    }

    #[test]
    fn every_opening_ends_fully_open() {
        for opening in Opening::ALL {
            let last = at(opening, 1.);
            assert!((0..6).all(|slice| last.slice(slice, 6) == Part::OPEN));
            assert_eq!([last.center(), last.ring()], [Part::OPEN; 2]);
            assert_eq!(last.zoom(), 1.);
        }
    }
}
