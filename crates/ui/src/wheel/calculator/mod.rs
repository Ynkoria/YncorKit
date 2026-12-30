mod currency;
mod history;
mod keypad;
mod letters;
mod reading;
mod units;

use crate::main_window::{MainWindow, NextControl, PreviousControl};
use crate::style::*;
use crate::text_box::{Changed, Expanded, Submitted, TextBox};
use currency::Currency;
use gpui::prelude::*;
use gpui::*;
use reading::Reading;
use serde::{Deserialize, Serialize};
use std::cell::Cell;
use std::rc::Rc;
use super::cover::open_popup;
use super::slide::{Slide, away};
use yncorkit_calculator::{CATEGORIES, Category, Rules, calculate, format_result};
use yncorkit_platform::memory;
use yncorkit_platform::overlay::{Dock, self};
use yncorkit_platform::shortcut::ScreenPoint;

const WIDTH: f32 = 420.;
const TOP: f32 = 44.;
const EDGE: f32 = 18.;
const START_HEIGHT: f32 = 700.;
const MAX_HISTORY: usize = 12;
const CATCH_CLICKS: u32 = 0x00000001;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Mode {
    #[default]
    Normal,
    Scientific,
    Units,
    Currency,
}

impl Mode {
    pub const ALL: [(Self, &str); 4] = [
        (Self::Normal, "normal"),
        (Self::Scientific, "scientific"),
        (Self::Units, "units"),
        (Self::Currency, "currency"),
    ];
}

pub struct Calculator {
    main: Entity<MainWindow>,
    input: Entity<TextBox>,
    mode: Mode,
    rules: Rules,
    decimal: SharedString,
    category: &'static Category,
    unit: usize,
    currency: Currency,
    history: Vec<(SharedString, SharedString)>,
    copied: bool,
    at: ScreenPoint,
    reading: Reading,
    height: Rc<Cell<f32>>,
    slide: Slide,
    _subscriptions: [Subscription; 4],
}

pub fn open(
    sum: String,
    converter: Option<String>,
    at: ScreenPoint,
    main: &Entity<MainWindow>,
    cx: &mut App,
) {
    let main = main.clone();
    let height = Rc::new(Cell::new(START_HEIGHT));
    let measured = height.clone();
    let place = move |native| overlay::dock(native, at, dock(Some(measured.get())));
    open_popup(cx, place, move |window, cx| {
        let mut calculator = Calculator::new(&sum, at, height, main, window, cx);
        if let Some(category) = converter {
            calculator.start_units(&category);
        }
        calculator
    });
}

fn dock(panel_height: Option<f32>) -> Dock {
    Dock {
        top: if panel_height.is_some() { TOP } else { 0. },
        width: panel_height.map(|_| WIDTH),
        height: panel_height,
        takes_focus: true,
    }
}

impl Calculator {
    fn new(
        sum: &str,
        at: ScreenPoint,
        height: Rc<Cell<f32>>,
        main: Entity<MainWindow>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let text = |name| main.read(cx).text(name);
        let (hint, decimal) = (text("wheel.calculator_example"), text("number.decimal"));
        let options = main.read(cx).settings.tools.clone();
        let input = cx.new(|cx| TextBox::writing(hint, cx));
        input.update(cx, |input, cx| {
            input.set_text(sum, cx);
            input.focus.focus(window, cx);
        });
        let _subscriptions = [
            cx.subscribe(&input, |this, _, _: &Changed, cx| {
                this.copied = false;
                cx.notify();
            }),
            cx.subscribe(&input, |this, _, _: &Submitted, cx| this.finish(cx)),
            cx.subscribe(&input, |this, _, _: &Expanded, cx| this.finish(cx)),
            cx.on_release(|_, cx| cx.background_spawn(async { memory::release_unused() }).detach()),
        ];
        let mut calculator = Self {
            main,
            input,
            mode: options.calculator_start,
            rules: Rules {
                angle: options.angle(),
                decimal: decimal.chars().next().unwrap_or('.'),
            },
            decimal,
            category: &CATEGORIES[0],
            unit: 2,
            currency: Currency::new(options.currency_from, options.currency_to),
            history: Vec::new(),
            copied: false,
            at,
            reading: Reading::default(),
            height,
            slide: Slide::new(),
            _subscriptions,
        };
        if calculator.mode == Mode::Currency {
            calculator.load_rates(cx);
        }
        calculator
    }

    fn text(&self, name: &str, cx: &App) -> SharedString {
        self.main.read(cx).text(name)
    }

    fn value(&self, cx: &App) -> Option<f64> {
        let text = self.input.read(cx).text();
        if self.mode != Mode::Currency {
            return calculate(text, self.rules);
        }
        let Currency { rates, from, to, .. } = &self.currency;
        let value = rates.as_ref()?.calculate(text, from, to, self.rules)?;
        Some((value * 100.).round() / 100.)
    }

    fn written(&self, value: f64) -> SharedString {
        format_result(value, &self.decimal).into()
    }

    fn remember(&mut self, cx: &App) -> Option<SharedString> {
        let mut answer = self.written(self.value(cx)?);
        let sum = SharedString::from(self.input.read(cx).text().trim().to_owned());
        let shown = answer.clone();
        if self.mode == Mode::Currency {
            answer = format!("{answer} {}", self.currency.to).into();
        }
        let is_known = self.history.first().is_some_and(|last| *last == (sum.clone(), answer.clone()));
        if sum != answer && !is_known {
            self.history.insert(0, (sum, answer));
            self.history.truncate(MAX_HISTORY);
        }
        Some(shown)
    }

    fn finish(&mut self, cx: &mut Context<Self>) {
        let Some(answer) = self.remember(cx) else {
            return;
        };
        if self.mode != Mode::Currency {
            self.input.update(cx, |input, cx| input.set_text(&answer, cx));
        }
        if self.main.read(cx).settings.tools.calculator_copies {
            self.copy(&answer, cx);
        }
        cx.notify();
    }

    fn copy(&self, text: &SharedString, cx: &mut Context<Self>) {
        cx.write_to_clipboard(ClipboardItem::new_string(text.to_string()));
        let this = cx.weak_entity();
        cx.defer(move |cx| {
            let _ = this.update(cx, |this, cx| {
                this.copied = true;
                cx.notify();
            });
        });
    }

    fn choose_mode(&mut self, mode: Mode, window: &mut Window, cx: &mut Context<Self>) {
        self.mode = mode;
        if mode == Mode::Currency {
            self.load_rates(cx);
        }
        self.focus_input(window, cx);
        cx.notify();
    }

    fn mode_picker(&self, cx: &mut Context<Self>) -> Div {
        let modes = Mode::ALL.map(|(mode, name)| {
            let text = self.text(&format!("calculator.{name}"), cx);
            button(name, chosen(self.mode == mode), None, text)
                .flex_1()
                .px(px(4.))
                .on_click(cx.listener(move |this, _, window, cx| this.choose_mode(mode, window, cx)))
        });
        div().flex().gap(px(6.)).children(modes)
    }

    fn header(&self, cx: &mut Context<Self>) -> Div {
        div()
            .flex()
            .items_center()
            .gap(px(10.))
            .child(icon!("calculator").size(px(20.)).text_color(rgb(highlight_color())))
            .child(title(17., self.text("wheel.tool.calculator", cx)))
            .child(div().flex_1())
            .child(close_window("close_calculator"))
    }

    fn answer(&self, cx: &App) -> Div {
        let value = self.value(cx).map(|value| self.written(value));
        let unit = (self.mode == Mode::Currency && value.is_some()).then(|| self.currency.to.clone());
        let value = value.unwrap_or_else(|| "=".into());
        let note = self.copied.then(|| self.text("wheel.copied", cx));
        let size = if value.len() > 14 { 24. } else { 34. };
        div()
            .flex()
            .items_baseline()
            .justify_end()
            .gap(px(10.))
            .h(px(46.))
            .children(note.map(|note| div().text_size(font_size(12.5)).text_color(rgb(muted_color())).child(note)))
            .child(title(size, value).truncate().text_color(rgb(highlight_color())))
            .children(unit.map(|unit| title(17., unit.into())))
    }

    fn body(&self, cx: &mut Context<Self>) -> Div {
        let work = div().flex().flex_col().gap(px(12.));
        match self.mode {
            Mode::Units => work.child(self.units(cx)),
            Mode::Currency => work.child(self.currency(cx)).child(self.keypad(false, cx)),
            mode => work.child(self.keypad(mode == Mode::Scientific, cx)),
        }
    }

    fn measure(&mut self, height: f32, window: &Window, cx: &mut Context<Self>) {
        let height = (height + 2. * EDGE + 2.).ceil();
        if height != self.height.get() {
            self.height.set(height);
            if !self.reading.is_on {
                self.move_window(window, cx);
            }
        }
    }

    fn panel(
        &self,
        slid: f32,
        shown: f32,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        let this = cx.entity();
        let measured = canvas(
            move |bounds, window, cx| {
                this.update(cx, |this, cx| this.measure(bounds.size.height.into(), window, cx));
            },
            |_, (), _, _| (),
        );
        let top = if self.reading.is_on { px(TOP) } else { px(0.) };
        let sum = panel()
            .flex()
            .flex_col()
            .flex_shrink_0()
            .gap(px(8.))
            .p(px(12.))
            .child(self.input.clone())
            .when(self.mode != Mode::Units, |sum| sum.child(self.answer(cx)));
        let content = div()
            .relative()
            .flex()
            .flex_col()
            .flex_shrink_0()
            .gap(px(14.))
            .opacity(shown)
            .child(measured.absolute().inset_0().size_full())
            .child(self.header(cx))
            .child(self.mode_picker(cx))
            .child(sum)
            .child(self.reading_bar(cx))
            .child(self.body(cx))
            .child(self.history(cx));
        div()
            .id("calculator")
            .absolute()
            .top(top)
            .max_h(window.viewport_size().height - top)
            .flex()
            .flex_col()
            .right(away(WIDTH, slid))
            .w(px(WIDTH))
            .p(px(EDGE))
            .overflow_y_scroll()
            .rounded_l(corner_size(12.))
            .border_1()
            .border_r_0()
            .border_color(faded(highlight_color(), 0x80))
            .bg(faded(surface_color(), 0xf2))
            .cursor_default()
            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .child(content)
    }
}

impl Render for Calculator {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let (slid, shown) = self.slide.progress(WIDTH, window);
        div()
            .size_full()
            .relative()
            .overflow_hidden()
            .bg(rgba(CATCH_CLICKS))
            .when(self.reading.is_on, |area| area.cursor(CursorStyle::Crosshair))
            .font(app_font())
            .text_size(font_size(14.))
            .text_color(rgb(text_color()))
            .on_action(|_: &NextControl, window, cx| window.focus_next(cx))
            .on_action(|_: &PreviousControl, window, cx| window.focus_prev(cx))
            .on_key_down(|event, window, _| {
                if matches!(event.keystroke.key.as_str(), "escape" | "f11") {
                    window.remove_window();
                }
            })
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|this, event, _, cx| this.start_drag(event, cx)),
            )
            .on_mouse_move(cx.listener(|this, event, _, cx| this.follow_drag(event, cx)))
            .on_mouse_up(
                MouseButton::Left,
                cx.listener(|this, _, window, cx| this.stop_drag(window, cx)),
            )
            .children(self.selection())
            .child(self.panel(slid, shown, window, cx))
    }
}

pub fn close_window(id: &'static str) -> Stateful<Div> {
    div()
        .id(id)
        .role(Role::Button)
        .tab_index(0)
        .p(px(8.))
        .rounded(corner_size(6.))
        .cursor_pointer()
        .hover(|style| style.bg(shade(0x24)))
        .focus_visible(|style| style.bg(shade(0x24)))
        .child(icon!("close").size(px(12.)).text_color(rgb(text_color())))
        .on_click(|_, window, _| window.remove_window())
}

pub fn chosen(chosen: bool) -> ButtonKind {
    if chosen { ButtonKind::Accent } else { ButtonKind::Plain }
}
