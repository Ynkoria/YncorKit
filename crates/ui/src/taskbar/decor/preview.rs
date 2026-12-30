use super::corners::CornerScene;
use super::drawing::{Piece, painted};
use super::frame::FrameScene;
use super::hearing::Colors;
use super::part::Half;
use crate::style::*;
use crate::taskbar::palettes::wanted_tones;
use crate::taskbar::settings::{CornerStyle, FrameStyle, Layer, Low, MusicStyle, Span};
use crate::taskbar::visuals::Tones;
use crate::taskbar::visuals::corners::Nook;
use crate::taskbar::visuals::frames::Rim;
use crate::wheel::main_is_seen;
use gpui::prelude::*;
use gpui::*;
use std::cell::Cell;
use std::rc::Rc;
use std::time::{Duration, Instant};
use yncorkit_audio::Example;
use yncorkit_platform::overlay;

const HEIGHT: f32 = 340.;
const ZOOM: f32 = 0.42;
const FRAME: Duration = Duration::from_millis(33);
const REST: Duration = Duration::from_millis(900);
const LONGEST_STEP: f32 = 0.1;
const TASKBAR: f32 = 20.;
const WINDOW: [f32; 4] = [0.27, 0.16, 0.46, 0.58];
const SKY: [u32; 2] = [0x2b2440, 0x4a3550];

pub struct DecorPreview {
    half: Half,
    corner_style: CornerStyle,
    frame_style: FrameStyle,
    corners: CornerScene,
    frame: FrameScene,
    colors: Colors,
    tones: Tones,
    example: Example,
    width: Rc<Cell<f32>>,
    last: Instant,
    _play: Option<Task<()>>,
}

impl DecorPreview {
    pub fn new(corner_style: CornerStyle, frame_style: FrameStyle) -> Self {
        Self {
            half: Half::Corners,
            corner_style,
            frame_style,
            corners: CornerScene::default(),
            frame: FrameScene::default(),
            colors: Colors::default(),
            tones: Tones::new([0xffffff; 3]),
            example: Example::default(),
            width: Rc::new(Cell::new(1000.)),
            last: Instant::now(),
            _play: None,
        }
    }

    pub fn show(&mut self, corner_style: CornerStyle, frame_style: FrameStyle, cx: &mut Context<Self>) {
        (self.corner_style, self.frame_style) = (corner_style, frame_style);
        cx.notify();
    }

    pub fn play(&mut self, half: Option<Half>, cx: &mut Context<Self>) {
        let Some(half) = half else {
            self._play = None;
            return;
        };
        self.half = half;
        cx.notify();
        if self._play.is_some() {
            return;
        }
        self._play = Some(cx.spawn(async move |this, cx| {
            loop {
                let is_moving = this.update(cx, |this, cx| {
                    let is_moving = overlay::animations_enabled() && main_is_seen(cx);
                    if is_moving {
                        this.step();
                        cx.notify();
                    }
                    is_moving
                });
                let Ok(is_moving) = is_moving else {
                    return;
                };
                cx.background_executor().timer(if is_moving { FRAME } else { REST }).await;
            }
        }));
    }

    fn music(&self) -> &MusicStyle {
        match self.half {
            Half::Corners => &self.corner_style.music,
            Half::Frame => &self.frame_style.music,
        }
    }

    fn step(&mut self) {
        let passed = self.last.elapsed().as_secs_f32().min(LONGEST_STEP);
        self.last = Instant::now();
        let music = self.music().clone();
        let manner = music.manner(music.kind, false);
        self.example.step(passed, &manner);
        self.tones = self.colors.step(wanted_tones(&music, None, &[]), &music, passed);
        let (sound, passed) = (self.example.sound(), passed * music.pace());
        match self.half {
            Half::Corners => self.corners.step(&self.corner_style, sound, passed, manner.is_calm),
            Half::Frame => {
                let rim = self.rim(self.frame_area());
                self.frame.step(&self.frame_style, &rim, sound, passed, manner.is_calm);
            }
        }
    }

    fn rim(&self, [_, _, width, height]: [f32; 4]) -> Rim {
        Rim::new(width / ZOOM, height / ZOOM, self.frame_style.thickness as f32)
    }

    fn frame_area(&self) -> [f32; 4] {
        let (width, style) = (self.width.get(), &self.frame_style);
        let base = match style.span {
            Span::Screen => [0., 0., width, HEIGHT],
            Span::Free => [0., 0., width, HEIGHT - TASKBAR],
            Span::Window => {
                let [left, top, wide, tall] = WINDOW;
                let thick = style.thickness as f32 * ZOOM;
                let window = [left * width, top * HEIGHT, wide * width, tall * HEIGHT];
                [window[0] - thick, window[1] - thick, window[2] + 2. * thick, window[3] + 2. * thick]
            }
        };
        let inset = (style.inset as f32 * ZOOM).min(base[3] / 4.);
        [base[0] + inset, base[1] + inset, base[2] - 2. * inset, base[3] - 2. * inset]
    }

    fn paint_corner(&self, nook: Nook) -> Div {
        let style = &self.corner_style;
        let side = (style.size as f32 * ZOOM * 1.15).min(HEIGHT / 2.);
        let [across, down] = [style.across, style.down].map(|value| (value as f32 * ZOOM).min(HEIGHT / 2.));
        let low = if nook.is_top() || style.low == Low::Exact { 0. } else { TASKBAR };
        let drawing = self.corners.drawing(nook, style, self.tones);
        let place = div().absolute().size(px(side));
        let place = if nook.is_left() { place.left(px(across)) } else { place.right(px(across)) };
        let place = if nook.is_top() { place.top(px(down)) } else { place.bottom(px(down + low)) };
        place.child(painted(&drawing, Piece::whole(style.music.opacity as f32 / 100.)))
    }

    fn paint_frame(&self) -> Vec<Div> {
        let area = self.frame_area();
        let ([left, top, width, height], style) = (area, &self.frame_style);
        let drawing = self.frame.drawing(style, self.rim(area), [0., 0.], ZOOM, self.tones);
        let thick = style.thickness as f32 * ZOOM;
        let (across, down) = (thick / width, thick / height);
        let [has_left, has_top, has_right, has_bottom] = style.sides;
        let first = if has_top { down } else { 0. };
        let long = 1. - first - if has_bottom { down } else { 0. };
        let opacity = style.music.opacity as f32 / 100.;
        let pieces = [
            (has_left, [0., first, across, long]),
            (has_top, [0., 0., 1., down]),
            (has_right, [1. - across, first, across, long]),
            (has_bottom, [0., 1. - down, 1., down]),
        ];
        let pieces = pieces.into_iter().filter(|(is_on, _)| *is_on);
        let place = |(_, area)| {
            div()
                .absolute()
                .left(px(left))
                .top(px(top))
                .w(px(width))
                .h(px(height))
                .child(painted(&drawing, Piece { area, opacity }))
        };
        pieces.map(place).collect()
    }
}

fn window() -> Div {
    let [left, top, width, height] = WINDOW.map(relative);
    let line = |width: f32| div().h(px(6.)).w(relative(width)).rounded_full().bg(rgba(0xffffff2a));
    let dots = [0; 3].map(|_| div().size(px(6.)).rounded_full().bg(rgba(0xffffff50)));
    let heading = div()
        .flex()
        .items_center()
        .justify_end()
        .gap(px(6.))
        .h(px(20.))
        .px(px(9.))
        .bg(rgba(0xffffff12))
        .children(dots);
    let words = div().flex().flex_col().gap(px(9.)).p(px(16.)).children([0.4, 0.75, 0.62, 0.3].map(line));
    div()
        .absolute()
        .left(left)
        .top(top)
        .w(width)
        .h(height)
        .overflow_hidden()
        .rounded(px(6.))
        .bg(rgb(0x201c28))
        .child(heading)
        .child(words)
}

fn taskbar() -> Div {
    let icon = |color: u32| div().size(px(9.)).rounded(px(2.5)).bg(rgb(color));
    div()
        .absolute()
        .left_0()
        .right_0()
        .bottom_0()
        .h(px(TASKBAR))
        .flex()
        .items_center()
        .justify_center()
        .gap(px(7.))
        .bg(rgb(0x1a1720))
        .children([0x8fa3d9, 0xd9b48f, 0x8fd9b0, 0xd98fa8].map(icon))
}

impl Render for DecorPreview {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let known = self.width.clone();
        let measure = canvas(move |area, _, _| known.set(area.size.width.into()), |_, (), _, _| ());
        let screen = div()
            .relative()
            .flex_shrink_0()
            .w_full()
            .h(px(HEIGHT))
            .overflow_hidden()
            .rounded_b(corner_size(13.))
            .bg(blend(120., rgb(SKY[0]), rgb(SKY[1])))
            .child(measure.absolute().inset_0().size_full());
        let is_behind = self.half == Half::Corners && self.corner_style.layer == Layer::Behind;
        let drawn: Vec<_> = match self.half {
            Half::Corners => self.corner_style.open().map(|nook| self.paint_corner(nook)).collect(),
            Half::Frame => self.paint_frame(),
        };
        if is_behind {
            screen.child(taskbar()).children(drawn).child(window())
        } else {
            screen.child(window()).child(taskbar()).children(drawn)
        }
    }
}
