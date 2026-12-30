use super::drawing::{Drawing, Glass, Piece};
use crate::wheel::native_window;
use gpui::*;
use yncorkit_platform::bar::{Area, Order, lay, lift, see_through, show, show_in_recordings};

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Seat {
    pub area: Area,
    pub order: Order,
    pub is_private: bool,
}

pub struct Pane {
    window: WindowHandle<Glass>,
    native: isize,
    seat: Option<Seat>,
    pieces: Vec<Piece>,
    is_shown: bool,
}

impl Pane {
    pub async fn open(cx: &mut AsyncApp) -> Option<Self> {
        let options = WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(bounds(point(px(0.), px(0.)), size(px(64.), px(64.))))),
            titlebar: None,
            focus: false,
            show: false,
            kind: WindowKind::PopUp,
            is_movable: false,
            is_resizable: false,
            is_minimizable: false,
            window_background: WindowBackgroundAppearance::Transparent,
            ..WindowOptions::default()
        };
        let window = cx.update(|cx| cx.open_window(options, |_, cx| cx.new(|_| Glass::default()))).await.ok()?;
        let native = window.update(cx, |_, window, _| native_window(window)).ok().flatten()?;
        yncorkit_platform::overlay::prepare(native);
        see_through(native);
        Some(Self { window, native, seat: None, pieces: Vec::new(), is_shown: false })
    }

    pub fn show(&mut self, seat: Seat, pieces: Vec<Piece>, drawing: Option<Drawing>, cx: &mut App) {
        if drawing.is_some() || self.pieces != pieces {
            self.pieces.clone_from(&pieces);
            let _ = self.window.update(cx, |glass, _, cx| {
                glass.pieces = pieces;
                if drawing.is_some() {
                    glass.drawing = drawing;
                }
                cx.notify();
            });
        }
        let old = self.seat.replace(seat);
        let is_new = !std::mem::replace(&mut self.is_shown, true);
        if !is_new && old == Some(seat) {
            return;
        }
        let native = self.native;
        let changes_privacy = old.is_none_or(|old| old.is_private != seat.is_private);
        cx.spawn(async move |_| {
            if changes_privacy {
                show_in_recordings(native, !seat.is_private);
            }
            let _ = lay(native, seat.area, seat.order);
            if is_new {
                show(native, true);
            }
        })
        .detach();
    }

    pub fn moves_to(&self, seat: Seat) -> bool {
        self.seat != Some(seat)
    }

    pub fn is_shown(&self) -> bool {
        self.is_shown
    }

    pub fn lift(&self, cx: &App) {
        let (native, order) = (self.native, self.seat.map(|seat| seat.order).unwrap_or_default());
        if self.is_shown {
            cx.spawn(async move |_| lift(native, order)).detach();
        }
    }

    pub fn hide(&mut self, cx: &App) {
        if std::mem::replace(&mut self.is_shown, false) {
            let native = self.native;
            cx.spawn(async move |_| show(native, false)).detach();
        }
    }

    pub fn close(self, cx: &App) {
        cx.spawn(async move |cx| {
            let _ = self.window.update(cx, |_, window, _| window.remove_window());
        })
        .detach();
    }
}
