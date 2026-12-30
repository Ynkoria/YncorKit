use super::Bar;
use crate::style::*;
use crate::wheel::open_popup;
use gpui::prelude::*;
use gpui::*;
use std::rc::Rc;
use std::sync::Arc;
use yncorkit_platform::bar::{self, Area, Edge};
use yncorkit_platform::overlay;

const WIDTH: f32 = 250.;
const ROW: f32 = 30.;
const SPACE: f32 = 9.;
const SIDE: f32 = 6.;
const AWAY: f32 = 8.;
const MOST_ROWS: usize = 16;

type Act = Rc<dyn Fn(&mut Bar, &mut Context<Bar>)>;

pub enum Row {
    Line,
    Heading(SharedString),
    Choice { sign: Sign, text: SharedString, act: Act, closes: Option<isize> },
}

pub enum Sign {
    None,
    Icon(fn() -> Svg),
    Picture(Option<Arc<RenderImage>>),
}

impl Row {
    pub fn new(
        sign: Sign,
        text: impl Into<SharedString>,
        act: impl Fn(&mut Bar, &mut Context<Bar>) + 'static,
    ) -> Self {
        Self::Choice { sign, text: text.into(), act: Rc::new(act), closes: None }
    }

    pub fn closing(self, window: isize) -> Self {
        match self {
            Self::Choice { sign, text, act, .. } => Self::Choice { sign, text, act, closes: Some(window) },
            other => other,
        }
    }

    fn height(&self) -> f32 {
        if matches!(self, Self::Line) { SPACE } else { ROW }
    }
}

pub struct Menu {
    bar: WeakEntity<Bar>,
    rows: Vec<Row>,
    _subscription: Subscription,
}

impl Bar {
    pub fn close_menu(&mut self, cx: &mut Context<Self>) -> bool {
        let Some(menu) = self.menu.take() else {
            return false;
        };
        let id = menu.window_id();
        if !cx.windows().iter().any(|window| window.window_id() == id) {
            return false;
        }
        self.give_back();
        cx.defer(move |cx| {
            let _ = menu.update(cx, |_, window, _| window.remove_window());
        });
        true
    }

    pub fn open_menu(&mut self, rows: Vec<Row>, at: Pixels, cx: &mut Context<Self>) {
        self.close_menu(cx);
        self.before = self.front();
        let Some(state) = self.state.clone().filter(|_| !rows.is_empty()) else {
            return;
        };
        let length = |value: f32| (value * state.scale).round() as i32;
        let tall: f32 = rows.iter().take(MOST_ROWS).map(Row::height).sum::<f32>() + SIDE * 2. + 2.;
        let (width, height) = (length(WIDTH), length(tall));
        let (shelf, screen) = (state.shelf, state.screen);
        let left = shelf.left + length(at.into()) - width / 2;
        let left = left.min(screen.right() - width - length(AWAY)).max(screen.left + length(AWAY));
        let top = match self.style().shape.edge {
            Edge::Bottom => shelf.top - height - length(AWAY),
            Edge::Top => shelf.bottom() + length(AWAY),
        };
        let area = Area { left, top, width, height, corner: 0 };
        let bar = cx.weak_entity();
        let place = move |native| {
            overlay::round(native);
            bar::put(native, area)?;
            overlay::reveal(native);
            Ok(())
        };
        cx.defer(move |cx| {
            open_popup(cx, place, move |window, cx| Menu::new(bar, rows, window, cx));
        });
    }
}

impl Menu {
    fn new(bar: WeakEntity<Bar>, rows: Vec<Row>, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let mut was_active = false;
        let _subscription = cx.observe_window_activation(window, move |this, window, cx| {
            let is_active = window.is_window_active();
            if was_active && !is_active {
                this.leave(window, cx);
            }
            was_active = is_active;
        });
        let handle = window.window_handle().downcast::<Self>();
        let owner = bar.clone();
        cx.defer(move |cx| {
            let _ = owner.update(cx, |bar, _| bar.menu = handle);
        });
        Self { bar, rows, _subscription }
    }

    fn finish(&self, window: &mut Window, cx: &mut Context<Self>) {
        let bar = self.bar.clone();
        self.leave(window, cx);
        cx.defer(move |cx| {
            let _ = bar.update(cx, |bar, _| bar.give_back());
        });
    }

    fn leave(&self, window: &mut Window, cx: &mut Context<Self>) {
        let (bar, own) = (self.bar.clone(), window.window_handle().window_id());
        window.remove_window();
        cx.defer(move |cx| {
            let _ = bar.update(cx, |bar, _| {
                if bar.menu.is_some_and(|menu| menu.window_id() == own) {
                    bar.menu = None;
                }
            });
        });
    }

    fn row(&self, place: usize, row: &Row, cx: &mut Context<Self>) -> AnyElement {
        let (sign, text, act, closes) = match row {
            Row::Line => {
                let line = div().flex_shrink_0().h(px(1.)).mx(px(6.)).my(px((SPACE - 1.) / 2.));
                return line.bg(line_color()).into_any_element();
            }
            Row::Heading(text) => {
                return muted(12.)
                    .flex()
                    .flex_shrink_0()
                    .items_center()
                    .h(px(ROW))
                    .px(px(9.))
                    .truncate()
                    .child(text.clone())
                    .into_any_element();
            }
            Row::Choice { sign, text, act, closes } => (sign, text, act.clone(), *closes),
        };
        let sign = match sign {
            Sign::None => None,
            Sign::Icon(icon) => Some(icon().size(px(16.)).text_color(rgb(muted_color())).into_any_element()),
            Sign::Picture(Some(picture)) => Some(img(picture.clone()).size(px(18.)).into_any_element()),
            Sign::Picture(None) => Some(div().size(px(18.)).into_any_element()),
        };
        let end = closes.map(|handle| {
            div()
                .id("close")
                .flex()
                .flex_shrink_0()
                .items_center()
                .justify_center()
                .size(px(22.))
                .rounded(corner_size(5.))
                .hover(|style| style.bg(shade(0x24)))
                .child(icon!("close").size(px(12.)).text_color(rgb(muted_color())))
                .on_click(cx.listener(move |this, _, window, cx| {
                    cx.stop_propagation();
                    this.finish(window, cx);
                    bar::close(handle);
                }))
        });
        div()
            .id(place)
            .role(Role::Button)
            .aria_label(text.clone())
            .tab_index(0)
            .flex()
            .flex_shrink_0()
            .items_center()
            .gap(px(9.))
            .h(px(ROW))
            .px(px(9.))
            .rounded(corner_size(6.))
            .text_size(font_size(13.))
            .cursor_pointer()
            .hover(|style| style.bg(shade(0x18)))
            .focus_visible(|style| style.bg(shade(0x24)))
            .children(sign)
            .child(div().flex_1().min_w_0().truncate().child(text.clone()))
            .children(end)
            .on_aux_click(cx.listener(move |this, event: &ClickEvent, window, cx| {
                if let Some(handle) = closes.filter(|_| event.is_middle_click()) {
                    this.finish(window, cx);
                    bar::close(handle);
                }
            }))
            .on_click(cx.listener(move |this, _, window, cx| {
                let (bar, act) = (this.bar.clone(), act.clone());
                this.finish(window, cx);
                cx.defer(move |cx| {
                    let _ = bar.update(cx, |bar, cx| act(bar, cx));
                });
            }))
            .into_any_element()
    }
}

impl Render for Menu {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let rows: Vec<_> = self.rows.iter().enumerate().map(|(place, row)| self.row(place, row, cx)).collect();
        div()
            .id("menu")
            .size_full()
            .flex()
            .flex_col()
            .p(px(SIDE))
            .overflow_y_scroll()
            .border_1()
            .border_color(line_color())
            .bg(rgb(surface_color()))
            .font(app_font())
            .text_color(rgb(text_color()))
            .on_key_down(cx.listener(|this, event: &KeyDownEvent, window, cx| {
                if event.keystroke.key == "escape" {
                    this.finish(window, cx);
                }
            }))
            .children(rows)
    }
}
