use crate::style::*;
use gpui::prelude::*;
use gpui::*;
use super::{Calculator, Mode, chosen};
use yncorkit_calculator::{CATEGORIES, Category, Unit, convert};

impl Calculator {
    pub fn units(&self, cx: &mut Context<Self>) -> Div {
        let categories = CATEGORIES.iter().map(|category| {
            let text = self.text(&format!("calculator.{}", category.name), cx);
            button(category.name, chosen(category.name == self.category.name), None, text)
                .on_click(cx.listener(move |this, _, window, cx| {
                    this.choose_category(category, window, cx);
                }))
        });
        let categories: Vec<_> = categories.collect();
        let value = self.value(cx);
        let from = self.category.units.get(self.unit);
        let rows = self.category.units.iter().enumerate().map(|(index, unit)| {
            let result = value.zip(from).map(|(value, from)| convert(value, from, unit));
            self.unit_row(index, unit, result, cx)
        });
        let rows: Vec<_> = rows.collect();
        let hint = div()
            .text_size(font_size(13.))
            .text_color(rgb(if self.copied { highlight_color() } else { muted_color() }))
            .child(self.text(if self.copied { "wheel.copied" } else { "calculator.units_hint" }, cx));
        div()
            .flex()
            .flex_col()
            .gap(px(12.))
            .child(div().flex().flex_wrap().gap(px(6.)).children(categories))
            .child(hint)
            .child(div().flex().flex_col().gap(px(6.)).children(rows))
    }

    pub fn start_units(&mut self, name: &str) {
        self.mode = Mode::Units;
        if let Some(category) = CATEGORIES.iter().find(|category| category.name == name) {
            self.unit = category.usual();
            self.category = category;
        }
    }

    fn choose_category(
        &mut self,
        category: &'static Category,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.category = category;
        self.unit = category.usual();
        self.copied = false;
        self.focus_input(window, cx);
        cx.notify();
    }

    fn unit_row(
        &self,
        index: usize,
        unit: &Unit,
        result: Option<f64>,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        let is_source = index == self.unit;
        let name = self.text(&format!("unit.{}", unit.name), cx);
        let result = result.map(|result| self.written(result));
        let copy = result.clone().map(|result| {
            let text = self.text("notes.copy", cx);
            button(("copy", index), ButtonKind::Plain, None, text).on_click(cx.listener(
                move |this, _, _, cx| {
                    cx.stop_propagation();
                    this.copy(&result, cx);
                },
            ))
        });
        div()
            .id(("unit", index))
            .role(Role::Button)
            .aria_label(name.clone())
            .tab_index(0)
            .flex()
            .items_center()
            .gap(px(14.))
            .h(px(40.))
            .px(px(14.))
            .rounded(corner_size(8.))
            .border_1()
            .border_color(shade(0x1c))
            .bg(shade(0x0d))
            .cursor_pointer()
            .hover(|style| style.bg(shade(0x1c)))
            .focus_visible(|style| style.border_color(rgb(highlight_color())))
            .when(is_source, |row| row.border_color(rgb(accent_color())).bg(faded(accent_color(), 0x40)))
            .child(div().w(px(150.)).child(name))
            .child(title(16., result.unwrap_or_default()).flex_1().min_w_0().truncate())
            .children(copy)
            .on_click(cx.listener(move |this, _, window, cx| {
                this.unit = index;
                this.focus_input(window, cx);
                cx.notify();
            }))
    }
}
