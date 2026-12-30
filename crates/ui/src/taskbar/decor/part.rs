use super::hearing::{Colors, Hearing};
use super::pane::{Pane, Seat};
use super::{Decor, Piece, corners, frame};
use crate::taskbar::palettes::wanted_tones;
use crate::taskbar::settings::{CornerStyle, Low, MusicStyle, Span};
use crate::taskbar::visuals::Tones;
use crate::taskbar::visuals::frames::Rim;
use gpui::*;
use std::time::{Duration, Instant};
use yncorkit_platform::bar::{Area, Order, front_area};
use yncorkit_platform::screen;

const EASING: f32 = 0.13;
const SMOOTH: Duration = Duration::from_millis(33);
const FOLLOWING: Duration = Duration::from_millis(90);
const RESTING: Duration = Duration::from_millis(150);
const HIDDEN: Duration = Duration::from_millis(600);
const RAISE: Duration = Duration::from_millis(1000);
const SETTLED: f32 = 0.01;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Half {
    Corners,
    Frame,
}

impl Half {
    pub const ALL: [Self; 2] = [Self::Corners, Self::Frame];
}

#[derive(Default)]
pub struct Part {
    pub hearing: Hearing,
    colors: Colors,
    panes: [Option<Pane>; 4],
    opacity: [f32; 4],
    raised: Option<Instant>,
    is_opening: bool,
    _play: Option<Task<()>>,
}

struct Moment {
    passed: f32,
    tones: Tones,
    presence: f32,
    moves: bool,
    is_calm: bool,
}

impl Part {
    pub fn close(&mut self, cx: &App) {
        if let Some(play) = self._play.take()
            && self.is_opening
        {
            play.detach();
        }
        self.opacity = [0.; 4];
        self.hearing.woke();
        self.panes.iter_mut().filter_map(Option::take).for_each(|pane| pane.close(cx));
    }

    fn drop_unused(&mut self, used: [bool; 4], cx: &App) {
        for (pane, is_used) in self.panes.iter_mut().zip(used) {
            if !is_used && let Some(pane) = pane.take() {
                pane.close(cx);
            }
        }
    }

    fn ease(&mut self, place: usize, wanted: f32, passed: f32) -> f32 {
        let opacity = &mut self.opacity[place];
        *opacity += (wanted - *opacity) * (1. - (-passed / EASING).exp());
        if (wanted - *opacity).abs() < SETTLED {
            *opacity = wanted;
        }
        *opacity
    }

    fn raise(&mut self, cx: &App) {
        if self.raised.is_none_or(|raised| raised.elapsed() > RAISE) {
            self.raised = Some(Instant::now());
            self.panes.iter().flatten().for_each(|pane| pane.lift(cx));
        }
    }
}

impl Decor {
    fn used(&self, half: Half) -> [bool; 4] {
        match half {
            Half::Corners => self.look.settings.corners.corners.map(|corner| corner.is_on),
            Half::Frame => self.look.settings.frame.sides,
        }
    }

    pub(super) fn play(&mut self, half: Half, cx: &mut Context<Self>) {
        let used = self.used(half);
        let part = &mut self.parts[half as usize];
        part.drop_unused(used, cx);
        if part.is_opening {
            return;
        }
        if let Some(place) = part.panes.iter().zip(used).position(|(pane, is_used)| is_used && pane.is_none()) {
            part.is_opening = true;
            part._play = Some(cx.spawn(async move |this, cx| Self::open_pane(this, half, place, cx).await));
            return;
        }
        part._play = Some(cx.spawn(async move |this, cx| {
            while let Ok(wait) = this.update(cx, |this, cx| this.step(half, cx)) {
                cx.background_executor().timer(wait).await;
            }
        }));
    }

    async fn open_pane(this: WeakEntity<Self>, half: Half, place: usize, cx: &mut AsyncApp) {
        let mut pane = Pane::open(cx).await;
        let is_open = pane.is_some();
        let _ = this.update(cx, |this, cx| {
            this.parts[half as usize].is_opening = false;
            if is_open && this.is_wanted(half) && this.used(half)[place] {
                this.parts[half as usize].panes[place] = pane.take();
                this.wake_resting(half);
            }
            if is_open && this.is_wanted(half) {
                this.play(half, cx);
            }
        });
        if let Some(pane) = pane {
            cx.update(|cx| pane.close(cx));
        }
    }

    fn step(&mut self, half: Half, cx: &mut Context<Self>) -> Duration {
        let Some(ear) = &self.ear else {
            return HIDDEN;
        };
        let place = self.song_place(cx);
        let music: MusicStyle = self.music(half).clone();
        let wanted = wanted_tones(&music, self.cover, &[]);
        let part = &mut self.parts[half as usize];
        let passed = part.hearing.step(ear, &music, place, self.saves_power);
        let tones = part.colors.step(wanted, &music, passed);
        let presence = part.hearing.presence(music.at_rest) * music.opacity as f32 / 100.;
        let is_calm = music.manner(music.kind, self.saves_power).is_calm;
        let moves = part.hearing.is_heard();
        let moment = Moment { passed, tones, presence, moves, is_calm };
        let is_settled = match half {
            Half::Corners => self.step_corners(&moment, cx),
            Half::Frame => self.step_frame(&moment, cx),
        };
        if moves {
            Duration::from_secs_f32(1. / music.used_rate(self.saves_power) as f32)
        } else if !is_settled {
            SMOOTH
        } else if presence <= 0. {
            HIDDEN
        } else if half == Half::Frame && self.look.settings.frame.span == Span::Window {
            FOLLOWING
        } else {
            RESTING
        }
    }

    fn step_corners(&mut self, moment: &Moment, cx: &mut Context<Self>) -> bool {
        let Some(state) = &self.state else {
            return true;
        };
        let style: &CornerStyle = &self.look.settings.corners;
        let part = &mut self.parts[Half::Corners as usize];
        if moment.moves {
            let pace = style.music.pace();
            self.corners.step(style, part.hearing.sound(), moment.passed * pace, moment.is_calm);
        }
        let pointer = screen::pointer();
        let mut is_settled = true;
        for nook in style.open() {
            let place = nook as usize;
            let seat = corners::seat(nook, &self.look.settings, state);
            let near = corners::wanted_opacity(nook, style.near, seat.area, [pointer.x, pointer.y]);
            let wanted = moment.presence * near;
            let opacity = part.ease(place, wanted, moment.passed);
            is_settled &= opacity == wanted;
            let Some(pane) = &mut part.panes[place] else {
                continue;
            };
            if opacity <= 0. {
                pane.hide(cx);
                continue;
            }
            let pieces = corners::pieces(nook, style, state, seat.area, opacity);
            let draws = moment.moves || !pane.is_shown() || pane.moves_to(seat);
            let drawing = draws.then(|| self.corners.drawing(nook, style, moment.tones));
            pane.show(seat, pieces, drawing, cx);
        }
        if style.low == Low::Exact {
            part.raise(cx);
        }
        is_settled
    }

    fn step_frame(&mut self, moment: &Moment, cx: &mut Context<Self>) -> bool {
        let Some(state) = &self.state else {
            return true;
        };
        let style = &self.look.settings.frame;
        let part = &mut self.parts[Half::Frame as usize];
        let window = if style.span == Span::Window { front_area() } else { None };
        let Some(area) = frame::whole(style, state, window) else {
            part.panes.iter_mut().flatten().for_each(|pane| pane.hide(cx));
            part.opacity = [0.; 4];
            return true;
        };
        let scale = state.scale;
        let rim = Rim::new(area.width as f32 / scale, area.height as f32 / scale, style.thickness as f32);
        if moment.moves {
            let pace = style.music.pace();
            self.frame.step(style, &rim, part.hearing.sound(), moment.passed * pace, moment.is_calm);
        }
        let pointer = screen::pointer();
        let wanted = moment.presence * frame::wanted_opacity(style, area, scale, [pointer.x, pointer.y]);
        let opacity = part.ease(0, wanted, moment.passed);
        let thick = (style.thickness as f32 * scale).round() as i32;
        for (pane, strip) in part.panes.iter_mut().zip(frame::strips(area, style.sides, thick)) {
            let (Some(pane), Some(strip)) = (pane, strip) else {
                continue;
            };
            if opacity <= 0. {
                pane.hide(cx);
                continue;
            }
            let seat = Seat { area: strip, order: Order::Above, is_private: style.is_private };
            let draws = moment.moves || !pane.is_shown() || pane.moves_to(seat);
            let shift = shift(strip, area, scale);
            let drawing = draws.then(|| self.frame.drawing(style, rim, shift, 1., moment.tones));
            pane.show(seat, vec![Piece::whole(opacity)], drawing, cx);
        }
        if style.span == Span::Screen {
            part.raise(cx);
        }
        opacity == wanted
    }
}

fn shift(strip: Area, area: Area, scale: f32) -> [f32; 2] {
    [(strip.left - area.left) as f32 / scale, (strip.top - area.top) as f32 / scale]
}
