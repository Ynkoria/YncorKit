use crate::main_window::{MainWindow, NextControl, PreviousControl};
use crate::style::*;
use gpui::prelude::*;
use gpui::*;
use std::time::{Duration, Instant};
use super::control::{Choice, choose};
use super::panel::{EXTRA_WIDTH, HEIGHT, Panel};
use super::{Face, MARGIN, Shape, Tool, WheelSettings};
use yncorkit_platform::overlay::Side;

const OPENING: Duration = Duration::from_millis(240);
const FRAME: Duration = Duration::from_millis(15);

pub struct WheelWindow {
    settings: WheelSettings,
    radius: f32,
    labels: Vec<SharedString>,
    opened_at: Option<Instant>,
    pub panel: Option<Panel>,
    highlighted: Option<usize>,
    focus: FocusHandle,
    _subscription: Subscription,
}

impl WheelWindow {
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let mut was_active = false;
        let _subscription = cx.observe_window_activation(window, move |this, window, cx| {
            let active = window.is_window_active();
            if was_active && !active && this.opened_at.is_some() {
                choose(Choice::Nothing, cx);
            }
            was_active = active;
        });
        window.on_window_should_close(cx, |_, cx| {
            choose(Choice::Nothing, cx);
            false
        });
        Self {
            settings: WheelSettings::default(),
            radius: WheelSettings::default().radius(),
            labels: Vec::new(),
            opened_at: None,
            panel: None,
            highlighted: None,
            focus: cx.focus_handle(),
            _subscription,
        }
    }

    pub fn set_look(&mut self, settings: WheelSettings, labels: Vec<SharedString>) {
        self.settings = settings;
        self.labels = labels;
    }

    pub fn open(&mut self, radius: f32, window: &mut Window, cx: &mut Context<Self>) {
        self.radius = radius;
        self.opened_at = Some(Instant::now());
        self.highlighted = None;
        window.focus(&self.focus, cx);
        cx.notify();
    }

    pub fn clear(&mut self, cx: &mut Context<Self>) {
        self.opened_at = None;
        self.panel = None;
        self.highlighted = None;
        cx.notify();
    }

    pub fn light(&self) -> u32 {
        highlight_color()
    }

    pub fn shortcut(&self) -> SharedString {
        self.settings.mouse.clone().into()
    }

    pub fn with_main(
        &self,
        cx: &mut Context<Self>,
        change: impl FnOnce(&mut MainWindow, &mut Context<MainWindow>),
    ) {
        if let Some(panel) = &self.panel {
            panel.main().update(cx, change);
        }
    }

    pub fn switch_panel(&mut self, tool: Tool, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(main) = self.panel.as_ref().map(Panel::main) {
            self.open_panel(tool, main, None, window, cx);
        }
    }

    fn shape(&self) -> Shape {
        Shape {
            count: self.settings.slices.len(),
            radius: self.radius,
        }
    }

    fn from_center(&self, position: Point<Pixels>) -> (f32, f32) {
        let (x, y) = self.center();
        (f32::from(position.x) - x, f32::from(position.y) - y)
    }

    fn center(&self) -> (f32, f32) {
        let middle = self.radius + MARGIN;
        let is_left = self.panel.as_ref().is_some_and(|panel| panel.side == Side::Left);
        let shift = if is_left { EXTRA_WIDTH } else { 0. };
        (middle + shift, middle.max(HEIGHT / 2.))
    }

    pub fn open_panel(
        &mut self,
        tool: Tool,
        main: Entity<MainWindow>,
        side: Option<Side>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.opened_at.is_none() {
            return;
        }
        let side = side.or(self.panel.as_ref().map(|panel| panel.side));
        let slice = self.settings.slices.iter().position(|used| *used == tool);
        self.highlighted = slice;
        window.focus(&self.focus, cx);
        let side = side.unwrap_or(Side::Right);
        self.panel = Some(Panel::new(tool, slice, side, main, window, cx));
        cx.notify();
    }

    pub fn choice_at(&self, x: f32, y: f32) -> Choice {
        match self.shape().slice_at(x, y).and_then(|slice| self.settings.slices.get(slice)) {
            Some(tool) => Choice::Tool(*tool),
            None => Choice::Nothing,
        }
    }

    fn point_at(&mut self, event: &MouseMoveEvent, cx: &mut Context<Self>) {
        let (x, y) = self.from_center(event.position);
        let free = self.panel.is_none() || self.shape().is_inside(x, y);
        let slice = self.shape().slice_at(x, y).filter(|_| free);
        let slice = slice.or(self.panel.as_ref().and_then(|panel| panel.slice));
        if slice != self.highlighted {
            self.highlighted = slice;
            cx.notify();
        }
    }

    fn click(&mut self, event: &MouseDownEvent, cx: &mut Context<Self>) {
        let (x, y) = self.from_center(event.position);
        let choice = if self.shape().is_center(x, y) {
            Choice::App
        } else if self.shape().is_inside(x, y) {
            self.choice_at(x, y)
        } else if self.panel.is_some() {
            return;
        } else {
            Choice::Nothing
        };
        choose(choice, cx);
    }

    fn press_key(&mut self, event: &KeyDownEvent, window: &Window, cx: &mut Context<Self>) {
        let count = self.settings.slices.len();
        let key = event.keystroke.key.as_str();
        if key == "escape" {
            return choose(Choice::Nothing, cx);
        }
        if key == "f11" {
            return self.enlarge(cx);
        }
        if !self.focus.is_focused(window) {
            return;
        }
        let chosen = match key {
            "enter" => self.highlighted,
            "right" | "down" => {
                self.highlighted = Some(self.highlighted.map_or(0, |slice| (slice + 1) % count));
                None
            }
            "left" | "up" => {
                let last = count - 1;
                self.highlighted = Some(self.highlighted.map_or(0, |slice| {
                    slice.checked_sub(1).unwrap_or(last)
                }));
                None
            }
            _ => key.parse::<usize>().ok().and_then(|number| number.checked_sub(1)),
        };
        if let Some(tool) = chosen.and_then(|slice| self.settings.slices.get(slice)) {
            choose(Choice::Tool(*tool), cx);
        }
        cx.notify();
    }

    pub fn progress(&self, opened_at: Instant, cx: &mut Context<Self>) -> f32 {
        let total = motion_time(OPENING).as_secs_f32();
        let passed = opened_at.elapsed().as_secs_f32();
        if passed >= total {
            return 1.;
        }
        cx.spawn(async |this, cx| {
            cx.background_executor().timer(FRAME).await;
            let _ = this.update(cx, |_, cx| cx.notify());
        })
        .detach();
        1. - (1. - passed / total).powi(3)
    }
}

impl Render for WheelWindow {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let area = div().size_full().font(app_font());
        let Some(opened_at) = self.opened_at else {
            return area;
        };
        let face = Face {
            settings: &self.settings,
            labels: &self.labels,
            highlighted: self.highlighted,
            radius: self.radius,
            progress: self.progress(opened_at, cx),
        };
        let (x, y) = self.center();
        let side = self.radius + MARGIN;
        let face = face.view().absolute().left(px(x - side)).top(px(y - side));
        let panel = self.panel_layer(self.shape(), (x, y), cx);
        area.track_focus(&self.focus)
            .on_mouse_move(cx.listener(|this, event, _, cx| this.point_at(event, cx)))
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|this, event, _, cx| this.click(event, cx)),
            )
            .on_mouse_down(
                MouseButton::Right,
                cx.listener(|_, _, _, cx| choose(Choice::Nothing, cx)),
            )
            .on_key_down(cx.listener(|this, event, window, cx| this.press_key(event, window, cx)))
            .on_action(|_: &NextControl, window, cx| window.focus_next(cx))
            .on_action(|_: &PreviousControl, window, cx| window.focus_prev(cx))
            .child(face)
            .children(panel)
    }
}
