use super::drawing::Drawing;
use crate::taskbar::settings::{FrameStyle, Near, Room, Span};
use crate::taskbar::visuals::frames::{Figure, Frame, Lap, Rim};
use crate::taskbar::visuals::{Ink, Paint, Pen, Tones};
use gpui::{point, px};
use std::cell::RefCell;
use std::rc::Rc;
use yncorkit_audio::Sound;
use yncorkit_platform::bar::{Area, State, Walls};

const DUSK: Ink = Ink { color: [0.039, 0.027, 0.047], alpha: 1. };
const DARKEST: f32 = 0.85;
const NEAR_EDGE: f32 = 14.;
const UNDER_POINTER: f32 = 0.15;
const SMALLEST: [i32; 2] = [240, 160];

pub struct FrameScene {
    figure: Figure,
    frame: Rc<RefCell<Box<dyn Frame>>>,
    sound: Sound,
}

impl Default for FrameScene {
    fn default() -> Self {
        let figure = Figure::default();
        Self { figure, frame: Rc::new(RefCell::new(figure.create())), sound: Sound::default() }
    }
}

impl FrameScene {
    pub fn step(&mut self, style: &FrameStyle, rim: &Rim, sound: &Sound, passed: f32, is_calm: bool) {
        if self.figure != style.figure {
            (self.figure, self.frame) = (style.figure, Rc::new(RefCell::new(style.figure.create())));
        }
        self.sound = sound.clone();
        self.frame.borrow_mut().step(sound, &Lap { rim, passed, variant: style.variant, is_calm });
    }

    pub fn drawing(
        &self,
        style: &FrameStyle,
        rim: Rim,
        [left, top]: [f32; 2],
        zoom: f32,
        tones: Tones,
    ) -> Drawing {
        let (frame, sound) = (self.frame.clone(), self.sound.clone());
        let (variant, sides) = (style.variant, style.sides);
        let shade = DUSK.clear(style.shadow as f32 / 100. * DARKEST);
        Rc::new(move |area, window, cx| {
            let corner = point(area.left() - px(left), area.top() - px(top));
            Pen::new(window, cx, corner).moved([0., 0.], 0., [zoom, zoom], |pen| {
                paint_shadow(&rim, sides, shade, pen);
                frame.borrow().paint(&sound, &Lap { rim: &rim, passed: 0., variant, is_calm: false }, &tones, pen);
            });
        })
    }
}

fn paint_shadow(rim: &Rim, [left, top, right, bottom]: [bool; 4], shade: Ink, pen: &mut Pen) {
    let (width, height, thick) = (rim.width, rim.height, rim.thick);
    let (far, low, clear) = (width - thick, height - thick, shade.clear(0.));
    let sides = [
        (left, [[0., 0.], [thick, thick], [thick, low], [0., height]], [[0., 0.], [thick, 0.]]),
        (top, [[0., 0.], [width, 0.], [far, thick], [thick, thick]], [[0., 0.], [0., thick]]),
        (right, [[width, 0.], [width, height], [far, low], [far, thick]], [[width, 0.], [far, 0.]]),
        (bottom, [[0., height], [thick, low], [far, low], [width, height]], [[0., height], [0., low]]),
    ];
    for (_, points, [from, to]) in sides.into_iter().filter(|(is_on, ..)| *is_on) {
        pen.shape(&points, Paint::Fade { from, to, first: shade, last: clear });
    }
}

pub fn walls(style: &FrameStyle) -> Walls {
    if !style.enabled || style.room == Room::Over || style.span == Span::Window {
        return Walls::default();
    }
    let thickness = (style.thickness + style.inset) as f32;
    Walls { sides: style.sides, thickness, only_free: style.span == Span::Screen }
}

pub fn whole(style: &FrameStyle, state: &State, window: Option<Area>) -> Option<Area> {
    let scaled = |value: u32| (value as f32 * state.scale).round() as i32;
    let base = match style.span {
        Span::Screen => state.screen,
        Span::Free => state.walled,
        Span::Window => {
            let window = window.filter(|window| window.width >= SMALLEST[0] && window.height >= SMALLEST[1])?;
            common(grown(window, scaled(style.thickness)), state.free)?
        }
    };
    let area = grown(base, -scaled(style.inset));
    let least = scaled(style.thickness) * 3;
    (area.width > least && area.height > least).then_some(area)
}

fn grown(area: Area, by: i32) -> Area {
    let (width, height) = (area.width + 2 * by, area.height + 2 * by);
    Area { left: area.left - by, top: area.top - by, width, height, corner: 0 }
}

fn common(first: Area, second: Area) -> Option<Area> {
    let (left, top) = (first.left.max(second.left), first.top.max(second.top));
    let width = first.right().min(second.right()) - left;
    let height = first.bottom().min(second.bottom()) - top;
    (width > 0 && height > 0).then_some(Area { left, top, width, height, corner: 0 })
}

pub fn strips(area: Area, sides: [bool; 4], thick: i32) -> [Option<Area>; 4] {
    let [_, top, _, bottom] = sides;
    let first = area.top + if top { thick } else { 0 };
    let last = area.bottom() - if bottom { thick } else { 0 };
    let side = Area { top: first, width: thick, height: last - first, ..area };
    let level = Area { height: thick, ..area };
    let places = [
        side,
        level,
        Area { left: area.right() - thick, ..side },
        Area { top: area.bottom() - thick, ..level },
    ];
    std::array::from_fn(|place| sides[place].then_some(places[place]))
}

pub fn wanted_opacity(style: &FrameStyle, area: Area, scale: f32, [x, y]: [i32; 2]) -> f32 {
    let reach = ((style.thickness as f32 + NEAR_EDGE) * scale) as i32;
    let away = [x - area.left, y - area.top, area.right() - x, area.bottom() - y];
    let is_inside = away.iter().all(|away| *away >= 0);
    let is_near = is_inside && away.iter().zip(style.sides).any(|(away, is_on)| is_on && *away < reach);
    if is_near && style.near == Near::Fade { UNDER_POINTER } else { 1. }
}

#[cfg(test)]
mod tests {
    use super::*;
    use yncorkit_platform::bar::Front;

    const SCREEN: Area = Area { left: 0, top: 0, width: 1920, height: 1080, corner: 0 };

    #[test]
    fn strips_cover_the_edge_once() {
        let all = strips(SCREEN, [true; 4], 36).map(|strip| strip.map_or(0, |strip| strip.width * strip.height));
        assert_eq!(all.iter().sum::<i32>(), 1920 * 1080 - (1920 - 72) * (1080 - 72));
        let [left, top, ..] = strips(SCREEN, [true, false, true, false], 36);
        assert_eq!((left.map(|left| (left.top, left.height)), top), (Some((0, 1080)), None));
    }

    #[test]
    fn a_window_frame_stays_around_the_window() {
        let free = Area { height: 1032, ..SCREEN };
        let state = State {
            shelf: free,
            screen: SCREEN,
            free,
            walled: free,
            scale: 1.,
            front: Front::Window,
            is_covered: false,
            is_awake: true,
            is_blocked: false, is_lifted: false, active: 0,
        };
        let style = FrameStyle { span: Span::Window, ..FrameStyle::default() };
        let window = Area { left: 100, top: 10, width: 800, height: 600, corner: 0 };
        let found = whole(&style, &state, Some(window));
        assert_eq!(found, Some(Area { left: 64, top: 0, width: 872, height: 646, corner: 0 }));
        assert_eq!(whole(&style, &state, Some(free)), Some(free));
        assert_eq!(whole(&style, &state, Some(Area { width: 90, ..window })), None);
        assert_eq!(whole(&style, &state, None), None);
        assert_eq!(walls(&style), Walls::default());
    }

    #[test]
    fn the_frame_steps_aside_for_the_pointer() {
        let style = FrameStyle::default();
        assert_eq!(wanted_opacity(&style, SCREEN, 1., [10, 500]), UNDER_POINTER);
        assert_eq!(wanted_opacity(&style, SCREEN, 1., [500, 500]), 1.);
        assert_eq!(wanted_opacity(&style, SCREEN, 1., [-40, 500]), 1.);
        let open = FrameStyle { sides: [false, true, true, true], ..style };
        assert_eq!(wanted_opacity(&open, SCREEN, 1., [10, 500]), 1.);
    }
}
