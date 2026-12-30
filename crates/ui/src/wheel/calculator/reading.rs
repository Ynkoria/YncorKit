use crate::style::*;
use gpui::*;
use std::sync::Arc;
use super::letters::{known_letters, picture};
use super::super::control::native_window;
use super::super::cover::drag::Drag;
use super::super::cover::shade::around;
use super::{Calculator, dock};
use yncorkit_calculator::{Alphabet, find_number, read_lines, solve};
use yncorkit_platform::journal;
use yncorkit_platform::{overlay, screen};

const SMALLEST: u32 = 6;

#[derive(Default)]
pub struct Reading {
    pub is_on: bool,
    drag: Option<Drag>,
    state: State,
    letters: Option<Arc<Alphabet>>,
    waiting: Option<screen::Capture>,
    learning: Option<Task<()>>,
    job: Option<Task<()>>,
}

#[derive(Clone, Copy, Default, PartialEq)]
enum State {
    #[default]
    Choosing,
    Reading,
    Read,
    Nothing,
    Failed,
}

enum Found {
    Sums(Vec<String>),
    Number(String),
}

impl Calculator {
    fn learn_letters(&mut self, cx: &mut Context<Self>) {
        if self.reading.learning.is_some() {
            return;
        }
        let job = cx.background_spawn(async { Arc::new(known_letters()) });
        self.reading.learning = Some(cx.spawn(async move |this, cx| {
            let letters = job.await;
            let _ = this.update(cx, |this, cx| {
                this.reading.letters = Some(letters);
                this.read(cx);
            });
        }));
    }

    pub fn reading_note(&self, cx: &App) -> SharedString {
        let name = match self.reading.state {
            _ if !self.reading.is_on => "paused",
            State::Choosing => "choose_on_screen",
            State::Reading => "reading",
            State::Read => "read",
            State::Nothing => "nothing_read",
            State::Failed => "not_captured",
        };
        self.text(&format!("calculator.{name}"), cx)
    }

    pub fn switch_reading(&mut self, window: &Window, cx: &mut Context<Self>) {
        self.reading.is_on = !self.reading.is_on;
        if self.reading.is_on {
            self.learn_letters(cx);
        }
        self.reading.drag = None;
        self.reading.state = State::Choosing;
        self.move_window(window, cx);
        cx.notify();
    }

    pub fn move_window(&self, window: &Window, cx: &mut Context<Self>) {
        let (at, place) = (self.at, dock((!self.reading.is_on).then(|| self.height.get())));
        if let Some(native) = native_window(window) {
            cx.spawn(async move |_, _| {
                if let Err(error) = overlay::dock(native, at, place) {
                    journal::note(format_args!("Could not move the calculator: {error}"));
                }
            })
            .detach();
        }
    }

    pub fn start_drag(&mut self, event: &MouseDownEvent, cx: &mut Context<Self>) {
        if !self.reading.is_on {
            return;
        }
        self.reading.drag = Some(Drag::new(event.position));
        self.reading.state = State::Choosing;
        self.reading.waiting = None;
        self.reading.job = None;
        cx.notify();
    }

    pub fn follow_drag(&mut self, event: &MouseMoveEvent, cx: &mut Context<Self>) {
        if let Some(drag) = self.reading.drag.as_mut().filter(|drag| drag.is_active) {
            drag.follow(event.position, false);
            cx.notify();
        }
    }

    pub fn stop_drag(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(drag) = self.reading.drag.as_mut().filter(|drag| drag.is_active) else {
            return;
        };
        drag.is_active = false;
        let area = drag.screen_area(window.scale_factor());
        self.focus_input(window, cx);
        cx.notify();
        if area[2] < SMALLEST || area[3] < SMALLEST {
            self.reading.drag = None;
            return;
        }
        let Some(native) = native_window(window) else {
            return;
        };
        self.reading.state = State::Reading;
        cx.on_next_frame(window, move |this, _, cx| this.copy_area(native, area, cx));
    }

    fn copy_area(&mut self, native: isize, area: [u32; 4], cx: &mut Context<Self>) {
        let job = cx.background_spawn(async move {
            screen::wait_for_redraw();
            screen::capture_inside(native, area)
        });
        self.reading.job = Some(cx.spawn(async move |this, cx| {
            let capture = job.await;
            let _ = this.update(cx, |this, cx| {
                match capture {
                    Ok(capture) => {
                        this.reading.waiting = Some(capture);
                        this.read(cx);
                    }
                    Err(_) => {
                        this.take(None, cx);
                        this.reading.state = State::Failed;
                    }
                }
            });
        }));
    }

    fn read(&mut self, cx: &mut Context<Self>) {
        let Some(letters) = self.reading.letters.clone() else {
            return;
        };
        let Some(part) = self.reading.waiting.take() else {
            return;
        };
        let decimal = self.rules.decimal;
        let job = cx.background_spawn(async move {
            let lines = read_lines(&picture(&part), &letters);
            let sums: Vec<_> = solve(&lines, decimal).into_iter().map(|found| found.sum).collect();
            if sums.is_empty() {
                find_number(&lines, decimal).map(Found::Number)
            } else {
                Some(Found::Sums(sums))
            }
        });
        self.reading.job = Some(cx.spawn(async move |this, cx| {
            let found = job.await;
            let _ = this.update(cx, |this, cx| this.take(found, cx));
        }));
    }

    fn take(&mut self, found: Option<Found>, cx: &mut Context<Self>) {
        self.reading.state = if found.is_some() { State::Read } else { State::Nothing };
        self.reading.drag = None;
        match found {
            Some(Found::Sums(sums)) => {
                for sum in sums.iter().rev() {
                    self.input.update(cx, |input, cx| input.set_text(sum, cx));
                    self.remember(cx);
                }
            }
            Some(Found::Number(number)) => self.input.update(cx, |input, cx| {
                let continues = input.text().trim_end().ends_with(|letter| "+-×÷*/(^".contains(letter));
                if continues {
                    input.insert(&number, cx);
                } else {
                    input.set_text(&number, cx);
                }
            }),
            None => {}
        }
        cx.notify();
    }

    pub fn selection(&self) -> Option<impl IntoElement + use<>> {
        self.reading.drag.map(|drag| around(drag.area()))
    }

    pub fn reading_bar(&self, cx: &mut Context<Self>) -> Div {
        let name = if self.reading.is_on { "pause" } else { "resume" };
        let text = self.text(&format!("calculator.{name}"), cx);
        let pause = button("pause", ButtonKind::Plain, Some(icon!("solve")), text)
            .on_click(cx.listener(|this, _, window, cx| this.switch_reading(window, cx)));
        let is_missing = matches!(self.reading.state, State::Nothing | State::Failed);
        div()
            .flex()
            .items_center()
            .gap(px(12.))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .text_size(font_size(12.5))
                    .text_color(rgb(if is_missing { alert_color() } else { muted_color() }))
                    .child(self.reading_note(cx)),
            )
            .child(pause)
    }
}
