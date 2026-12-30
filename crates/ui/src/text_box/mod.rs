mod edit;
mod input;
mod keys;
mod paint;

pub use keys::bind_keys;

use crate::style::*;
use edit::TextEdit;
use gpui::prelude::*;
use gpui::*;
use std::ops::Range;

const LINE_HEIGHT: f32 = 20.;
const MAX_LINES: usize = 8;

pub struct Changed;
pub struct Submitted;
pub struct Expanded;

#[derive(Clone)]
struct Row {
    start: usize,
    line: ShapedLine,
}

pub struct TextBox {
    is_search: bool,
    is_compact: bool,
    edit: TextEdit,
    hint: SharedString,
    pub focus: FocusHandle,
    composing: Option<Range<usize>>,
    rows: Vec<Row>,
    bounds: Bounds<Pixels>,
    scroll: Point<Pixels>,
}

impl EventEmitter<Changed> for TextBox {}
impl EventEmitter<Submitted> for TextBox {}
impl EventEmitter<Expanded> for TextBox {}

impl TextBox {
    pub fn search(hint: SharedString, cx: &mut Context<Self>) -> Self {
        Self::new(true, hint, cx)
    }

    pub fn writing(hint: SharedString, cx: &mut Context<Self>) -> Self {
        Self::new(false, hint, cx)
    }

    pub fn with_lines(mut self) -> Self {
        self.edit.has_lines = true;
        self
    }

    pub fn compact(mut self) -> Self {
        self.is_compact = true;
        self
    }

    fn new(is_search: bool, hint: SharedString, cx: &mut Context<Self>) -> Self {
        Self {
            is_search,
            is_compact: false,
            edit: TextEdit::default(),
            hint,
            focus: cx.focus_handle().tab_stop(true).tab_index(0),
            composing: None,
            rows: Vec::new(),
            bounds: Bounds::default(),
            scroll: Point::default(),
        }
    }

    pub fn text(&self) -> &str {
        &self.edit.text
    }

    pub fn set_text(&mut self, text: &str, cx: &mut Context<Self>) {
        self.edit.select_all();
        self.edit.replace(self.edit.selection(), text);
        self.composing = None;
        self.changed(cx);
    }

    pub fn set_hint(&mut self, hint: SharedString, cx: &mut Context<Self>) {
        self.hint = hint;
        cx.notify();
    }

    fn clear(&mut self, cx: &mut Context<Self>) {
        self.edit = TextEdit::default();
        self.composing = None;
        self.changed(cx);
    }

    fn changed(&mut self, cx: &mut Context<Self>) {
        cx.emit(Changed);
        cx.notify();
    }

    fn move_to(&mut self, position: usize, extend: bool, cx: &mut Context<Self>) {
        self.edit.move_to(position.min(self.edit.text.len()), extend);
        cx.notify();
    }

    fn index_at(&self, position: Point<Pixels>) -> usize {
        let place = position - self.bounds.origin + self.scroll;
        self.index_in_line((place.y / px(LINE_HEIGHT)).max(0.) as usize, place.x)
    }

    fn index_in_line(&self, number: usize, x: Pixels) -> usize {
        let row = self.rows.get(number.min(self.rows.len().saturating_sub(1)));
        row.map_or(0, |row| row.start + row.line.closest_index_for_x(x))
    }

    fn place(&self, index: usize) -> Point<Pixels> {
        let number = self.rows.partition_point(|row| row.start <= index).saturating_sub(1);
        let x = self.rows.get(number).map_or(px(0.), |row| row.line.x_for_index(index - row.start));
        point(x, px(LINE_HEIGHT * number as f32))
    }

    fn change_line(&mut self, step: f32, cx: &mut Context<Self>) {
        let place = self.place(self.edit.head);
        let number = place.y / px(LINE_HEIGHT) + step;
        if number >= 0. && (number as usize) < self.rows.len() {
            self.move_to(self.index_in_line(number as usize, place.x), false, cx);
        }
    }

    fn press(&mut self, event: &MouseDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        self.focus.focus(window, cx);
        if event.click_count > 1 {
            self.edit.select_all();
            cx.notify();
        } else {
            self.move_to(self.index_at(event.position), event.modifiers.shift, cx);
        }
    }

    fn drag(&mut self, event: &MouseMoveEvent, window: &mut Window, cx: &mut Context<Self>) {
        if event.dragging() && self.focus.is_focused(window) {
            self.move_to(self.index_at(event.position), true, cx);
        }
    }

    fn visible_height(&self) -> f32 {
        let lines = self.edit.text.split('\n').count();
        LINE_HEIGHT * lines.min(MAX_LINES) as f32
    }

    fn clear_button(&self, cx: &mut Context<Self>) -> Stateful<Div> {
        div()
            .id("clear_search")
            .p(px(4.))
            .rounded(corner_size(4.))
            .cursor_pointer()
            .hover(|style| style.bg(shade(0x1c)))
            .child(icon!("close").size(px(10.)).text_color(rgb(muted_color())))
            .on_click(cx.listener(|this, _, _, cx| this.clear(cx)))
    }
}

impl Render for TextBox {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let filled = !self.edit.text.is_empty();
        let (role, height) = if self.is_search {
            (Role::SearchInput, 32.)
        } else if self.is_compact {
            (Role::TextInput, 24.)
        } else {
            (Role::TextInput, 20. + self.visible_height())
        };
        let area = div()
            .id("text_box")
            .role(role)
            .aria_label(self.hint.clone())
            .track_focus(&self.focus)
            .flex()
            .items_center()
            .gap(px(8.))
            .h(px(height))
            .py(px(if self.is_compact { 1. } else if self.is_search { 5. } else { 9. }))
            .px(px(10.))
            .rounded(corner_size(6.))
            .border_1()
            .border_color(line_color())
            .bg(faded(tone(0x3b3c42), 0x90))
            .text_size(font_size(14.))
            .line_height(px(LINE_HEIGHT))
            .cursor_text()
            .focus(|style| style.border_color(rgb(accent_color())))
            .on_mouse_down(MouseButton::Left, cx.listener(Self::press))
            .on_mouse_move(cx.listener(Self::drag))
            .when(self.is_search, |area| {
                area.child(icon!("search").size(px(16.)).text_color(rgb(muted_color())))
            })
            .child(self.text_area(cx))
            .when(filled && self.is_search, |area| area.child(self.clear_button(cx)));
        self.with_keys(area, cx)
    }
}
