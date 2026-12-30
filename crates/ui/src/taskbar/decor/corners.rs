use super::drawing::{Drawing, Piece};
use super::pane::Seat;
use crate::taskbar::settings::{Corner, CornerStyle, Layer, Low, Near, Shade, Share, Space};
use crate::taskbar::settings::BarSettings;
use crate::taskbar::visuals::corners::{Figure, Model, Nook, SIDE, Spot};
use crate::taskbar::visuals::{Ink, Paint, Pen, Tones};
use std::cell::RefCell;
use std::rc::Rc;
use yncorkit_audio::{BANDS, Sound};
use yncorkit_platform::bar::{Area, Edge, Front, Order, State};

const TURNS: [usize; 4] = [0, 1, 3, 2];
const SHARED_FORCE: f32 = 1.12;
const DUSK: u32 = 0x120d14;
const UNDER_POINTER: f32 = 0.1;
const OVER_BUTTONS: f32 = 0.12;
const TITLE_BUTTONS: [f32; 2] = [146., 40.];
const START_SIDE: [f32; 2] = [150., 50.];
const CLOCK_SIDE: [f32; 2] = [136., 50.];

type Shared = Rc<RefCell<Box<dyn Figure>>>;

struct Shown {
    model: Model,
    figure: Shared,
    sound: Sound,
}

pub struct CornerScene {
    shown: [Shown; 4],
    turn: usize,
}

impl Default for CornerScene {
    fn default() -> Self {
        Self { shown: std::array::from_fn(|_| Shown::new(Model::default())), turn: 0 }
    }
}

impl Shown {
    fn new(model: Model) -> Self {
        Self { model, figure: Rc::new(RefCell::new(model.create())), sound: Sound::default() }
    }
}

impl CornerScene {
    pub fn step(&mut self, style: &CornerStyle, sound: &Sound, passed: f32, is_calm: bool) {
        if sound.hit > 0. {
            self.turn = next_turn(self.turn, style);
        }
        for nook in style.open() {
            let Corner { model, variant, .. } = *style.of(nook);
            let place = nook as usize;
            if self.shown[place].model != model {
                self.shown[place] = Shown::new(model);
            }
            let shown = &mut self.shown[place];
            shown.sound = heard(sound, place, self.turn, style.share);
            shown.figure.borrow_mut().step(&shown.sound, &Spot { nook, passed, variant, is_calm });
        }
    }

    pub fn drawing(&self, nook: Nook, style: &CornerStyle, tones: Tones) -> Drawing {
        let shown = &self.shown[nook as usize];
        let (figure, sound) = (shown.figure.clone(), shown.sound.clone());
        let (variant, shade) = (style.of(nook).variant, style.shade);
        Rc::new(move |area, window, cx| {
            let side: f32 = area.size.width.min(area.size.height).into();
            let grow = [side / SIDE, side / SIDE];
            let (corner, grow) = match nook {
                Nook::TopLeft => (area.origin, grow),
                Nook::TopRight => (area.top_right(), [-grow[0], grow[1]]),
                Nook::BottomLeft => (area.bottom_left(), [grow[0], -grow[1]]),
                Nook::BottomRight => (area.bottom_right(), grow.map(|grow| -grow)),
            };
            Pen::new(window, cx, corner).moved([0., 0.], 0., grow, |pen| {
                paint_shade(shade, pen);
                let spot = Spot { nook, passed: 0., variant, is_calm: false };
                figure.borrow().paint(&sound, &spot, &tones, pen);
            });
        })
    }
}

fn paint_shade(shade: Shade, pen: &mut Pen) {
    let alpha = match shade {
        Shade::Off => return,
        Shade::Light => 0.17,
        Shade::Strong => 0.45,
    };
    let dusk = Ink::from(DUSK);
    let paint = Paint::Fade { from: [0., 0.], to: [SIDE / 2.; 2], first: dusk.clear(alpha), last: dusk.clear(0.) };
    pen.shape(&[[0., 0.], [SIDE, 0.], [0., SIDE]], paint);
}

fn next_turn(turn: usize, style: &CornerStyle) -> usize {
    let next = (1..=4).map(|step| (turn + step) % 4).find(|next| style.corners[TURNS[*next]].is_on);
    next.unwrap_or(turn)
}

fn heard(sound: &Sound, place: usize, turn: usize, share: Share) -> Sound {
    let mut heard = sound.clone();
    match share {
        Share::Together => {}
        Share::Shared => {
            let part = |band: usize| (place as f32 + band as f32 / (BANDS - 1) as f32) / 4.;
            for (band, level) in heard.bands.iter_mut().enumerate() {
                *level = (sound.band(part(band)) * SHARED_FORCE).min(1.);
            }
        }
        Share::Turns if TURNS[turn] == place => {}
        Share::Turns => (heard.hit, heard.beat) = (0., 0.),
    }
    heard
}

pub fn seat(nook: Nook, bar: &BarSettings, state: &State) -> Seat {
    let style = &bar.corners;
    let scaled = |value: f32| (value * state.scale).round() as i32;
    let is_exact = style.low == Low::Exact && !nook.is_top();
    let base = if is_exact { state.screen } else { state.free };
    let edge = bar.style.shape.edge;
    let floats = bar.enabled && bar.style.behavior.space == Space::Float && !is_exact;
    let is_by_bar = floats && (edge == Edge::Top) == nook.is_top();
    let room = if is_by_bar { scaled(bar.style.shape.space()) } else { 0 };
    let side = scaled(style.size as f32).min(base.width / 2).min(base.height / 2);
    let (across, down) = (scaled(style.across as f32), scaled(style.down as f32) + room);
    let left = if nook.is_left() { base.left + across } else { base.right() - across - side };
    let top = if nook.is_top() { base.top + down } else { base.bottom() - down - side };
    let order = if style.layer == Layer::Above { Order::Above } else { Order::Behind };
    Seat { area: Area { left, top, width: side, height: side, corner: 0 }, order, is_private: style.is_private }
}

pub fn wanted_opacity(nook: Nook, near: Near, area: Area, pointer: [i32; 2]) -> f32 {
    if near == Near::Stay {
        return 1.;
    }
    let across = if nook.is_left() { pointer[0] - area.left } else { area.right() - pointer[0] };
    let down = if nook.is_top() { pointer[1] - area.top } else { area.bottom() - pointer[1] };
    let [across, down] = [across, down].map(|away| away as f32 / area.width.max(1) as f32);
    let is_over = across > -0.05 && down > -0.05 && across < 1.02 && down < 1.02 && across + down < 1.55;
    if is_over { UNDER_POINTER } else { 1. }
}

pub fn pieces(nook: Nook, style: &CornerStyle, state: &State, area: Area, opacity: f32) -> Vec<Piece> {
    let is_low = style.low == Low::Exact;
    let guarded = match nook {
        Nook::TopRight if state.front == Front::Filling => TITLE_BUTTONS,
        Nook::BottomLeft if is_low => START_SIDE,
        Nook::BottomRight if is_low => CLOCK_SIDE,
        _ => return vec![Piece::whole(opacity)],
    };
    if style.layer == Layer::Behind {
        return vec![Piece::whole(opacity)];
    }
    let shift = [style.across, style.down].map(|value| value as f32);
    let side = area.width.max(1) as f32 / state.scale;
    let [wide, tall] = [0, 1].map(|way| ((guarded[way] - shift[way]) / side).clamp(0., 1.));
    if wide <= 0. || tall <= 0. {
        return vec![Piece::whole(opacity)];
    }
    let left = if nook.is_left() { [0., wide] } else { [1. - wide, 0.] };
    let top = if nook.is_top() { [0., tall] } else { [1. - tall, 0.] };
    vec![
        Piece { area: [left[0], top[0], wide, tall], opacity: opacity.min(OVER_BUTTONS) },
        Piece { area: [left[1], top[0], 1. - wide, tall], opacity },
        Piece { area: [0., top[1], 1., 1. - tall], opacity },
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    fn state() -> State {
        let screen = Area { left: 0, top: 0, width: 1920, height: 1080, corner: 0 };
        let free = Area { height: 1032, ..screen };
        State {
            shelf: Area { height: 1, ..screen },
            screen,
            free,
            walled: free,
            scale: 1.,
            front: Front::Filling,
            is_covered: false,
            is_awake: true,
            is_blocked: false, is_lifted: false, active: 0,
        }
    }

    #[test]
    fn corners_sit_in_their_corners() {
        let (mut bar, state) = (BarSettings::default(), state());
        let place = |bar: &BarSettings, nook| {
            let area = seat(nook, bar, &state).area;
            (area.left, area.top, area.right(), area.bottom())
        };
        assert_eq!(place(&bar, Nook::TopLeft), (0, 0, 280, 280));
        assert_eq!(place(&bar, Nook::BottomRight), (1640, 752, 1920, 1032));
        (bar.corners.low, bar.corners.across, bar.corners.down) = (Low::Exact, 10, 20);
        assert_eq!(place(&bar, Nook::BottomLeft), (10, 780, 290, 1060));
        assert_eq!(place(&bar, Nook::TopRight), (1630, 20, 1910, 300));
    }

    #[test]
    fn a_near_pointer_and_window_buttons_stay_free() {
        let (style, state) = (CornerStyle::default(), state());
        let area = Area { left: 1640, top: 0, width: 280, height: 280, corner: 0 };
        assert_eq!(wanted_opacity(Nook::TopRight, Near::Fade, area, [1900, 10]), UNDER_POINTER);
        assert_eq!(wanted_opacity(Nook::TopRight, Near::Fade, area, [1650, 270]), 1.);
        assert_eq!(wanted_opacity(Nook::TopRight, Near::Stay, area, [1900, 10]), 1.);
        let pieces = pieces(Nook::TopRight, &style, &state, area, 1.);
        let whole: f32 = pieces.iter().map(|piece| piece.area[2] * piece.area[3]).sum();
        assert!(pieces.len() == 3 && (whole - 1.).abs() < 0.001 && pieces[0].opacity == OVER_BUTTONS);
        assert_eq!(super::pieces(Nook::TopLeft, &style, &state, area, 0.7), vec![Piece::whole(0.7)]);
    }

    #[test]
    fn a_beat_visits_the_open_corners_in_turn() {
        let mut style = CornerStyle::default();
        style.corners[3].is_on = false;
        let mut turn = 0;
        let visited: Vec<_> = (0..4)
            .map(|_| {
                turn = next_turn(turn, &style);
                TURNS[turn]
            })
            .collect();
        assert_eq!(visited, [1, 2, 0, 1]);
    }
}
