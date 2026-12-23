use crate::style::*;
use gpui::prelude::*;
use gpui::*;
use std::time::{SystemTime, UNIX_EPOCH};
use super::ColorPanel;
use yncorkit_colors::{Color, Rule, contrast};

const DARK_INK: u32 = 0x292a2f;

impl ColorPanel {
    pub fn shuffle(&mut self, cx: &mut Context<Self>) {
        let time = SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default();
        self.palette.shuffle(time.as_nanos() as u64);
        self.copied = None;
        cx.notify();
    }

    pub fn palette_maker(&self, cx: &mut Context<Self>) -> Div {
        let colors = self.palette.colors.iter().enumerate();
        let columns = colors.map(|(place, color)| self.palette_color(place, *color, cx));
        let columns: Vec<_> = columns.collect();
        let copy = |name: &'static str, text: String| {
            let is_copied = self.copied.as_deref() == Some(text.as_str());
            let label = if is_copied { "wheel.copied".into() } else { format!("colors.{name}") };
            button(name, ButtonKind::Plain, None, self.text(&label, cx)).flex_1().px(px(4.)).on_click(
                cx.listener(move |this, _, _, cx| this.copy(text.clone(), cx)),
            )
        };
        let actions = div()
            .flex()
            .gap(px(6.))
            .child(copy("copy_css", self.palette.css_text()))
            .child(copy("copy_hex", self.palette.hex_text()));
        let shuffle = button("shuffle", ButtonKind::Plain, None, self.text("colors.shuffle", cx))
            .on_click(cx.listener(|this, _, _, cx| this.shuffle(cx)));
        div()
            .flex()
            .flex_col()
            .gap(px(10.))
            .child(self.rules(cx))
            .child(div().flex().children(columns))
            .child(muted(12.).child(self.text("colors.lock_hint", cx)))
            .child(shuffle)
            .child(actions)
    }

    fn rules(&self, cx: &mut Context<Self>) -> Div {
        let rules = Rule::ALL.map(|(rule, name)| {
            let is_used = self.palette.rule == rule;
            let kind = if is_used { ButtonKind::Accent } else { ButtonKind::Plain };
            button(name, kind, None, self.text(&format!("colors.{name}"), cx))
                .px(px(9.))
                .text_size(font_size(12.5))
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.palette.rule = rule;
                    this.palette.build(this.color);
                    this.copied = None;
                    cx.notify();
                }))
        });
        div().flex().flex_wrap().gap(px(6.)).children(rules)
    }

    fn palette_color(&self, place: usize, color: Color, cx: &mut Context<Self>) -> Div {
        let is_locked = self.palette.locked[place];
        let dark = Color::from(DARK_INK);
        let ink = if contrast(color, dark) > 4. { DARK_INK } else { 0xffffff };
        let lock = if is_locked { icon!("lock") } else { icon!("unlock") };
        let name = self.text(if is_locked { "colors.unlock" } else { "colors.lock" }, cx);
        div()
            .flex()
            .flex_col()
            .items_center()
            .flex_1()
            .gap(px(5.))
            .child(
                div()
                    .id(("lock", place))
                    .role(Role::Button)
                    .aria_label(name)
                    .tab_index(0)
                    .flex()
                    .items_center()
                    .justify_center()
                    .w_full()
                    .h(px(62.))
                    .bg(rgb(color.number()))
                    .border_1()
                    .border_color(transparent_black())
                    .when(place == 0, |area| area.rounded_l(corner_size(8.)))
                    .when(place == 4, |area| area.rounded_r(px(8.)))
                    .cursor_pointer()
                    .focus_visible(|style| style.border_color(rgb(text_color())))
                    .child(
                        lock.size(px(16.))
                            .text_color(rgb(ink))
                            .opacity(if is_locked { 1. } else { 0.35 }),
                    )
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.palette.locked[place] ^= true;
                        cx.notify();
                    })),
            )
            .child(
                self.swatch(("use", place), color, cx)
                    .bg(transparent_black())
                    .border_color(transparent_black())
                    .px(px(3.))
                    .rounded(corner_size(4.))
                    .text_size(font_size(11.5))
                    .child(color.hex()),
            )
    }
}
