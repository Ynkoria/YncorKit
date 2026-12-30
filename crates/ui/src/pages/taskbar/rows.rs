use crate::main_window::{Hue, MainWindow};
use crate::style::*;
use crate::taskbar::settings::{BarStyle, Held};
use super::picks::Pick;
use gpui::prelude::*;
use gpui::*;
use yncorkit_colors::Color;

const LABEL: f32 = 210.;

pub struct Range {
    pub id: &'static str,
    pub from: u32,
    pub to: u32,
    pub step: u32,
    pub unit: &'static str,
}

impl Range {
    pub const fn new(id: &'static str, [from, to]: [u32; 2], step: u32, unit: &'static str) -> Self {
        Self { id, from, to, step, unit }
    }
}

pub fn rows() -> Div {
    div().flex().flex_col().gap(px(13.))
}

pub fn chips() -> Div {
    div().flex().flex_1().flex_wrap().min_w_0().gap(px(7.))
}

pub fn row(label: SharedString, content: impl IntoElement) -> Div {
    div()
        .flex()
        .items_center()
        .gap(px(14.))
        .min_h(px(28.))
        .child(muted(13.5).w(px(LABEL)).flex_shrink_0().child(label))
        .child(content)
}

pub fn aside(label: SharedString, content: impl IntoElement) -> Div {
    div()
        .flex()
        .items_center()
        .justify_between()
        .gap(px(14.))
        .min_h(px(30.))
        .child(muted(13.5).flex_1().min_w_0().child(label))
        .child(content)
}

impl MainWindow {
    pub fn bar_choices<T: Copy + PartialEq + 'static>(
        &self,
        group: &'static str,
        all: &[T],
        name: fn(T) -> &'static str,
        used: T,
        set: fn(&mut BarStyle, T),
        cx: &mut Context<Self>,
    ) -> Div {
        self.held_choices(group, all, name, used, set, cx)
    }

    pub fn held_choices<S: Held, T: Copy + PartialEq + 'static>(
        &self,
        group: &'static str,
        all: &[T],
        name: fn(T) -> &'static str,
        used: T,
        set: fn(&mut S, T),
        cx: &mut Context<Self>,
    ) -> Div {
        let picks = all.iter().map(|choice| {
            let choice = *choice;
            let text = self.text(&format!("taskbar.{group}.{}", name(choice)));
            Pick::new(text, choice == used, move |this, cx| this.change_held(|held| set(held, choice), cx))
        });
        let picker = self.picker(group, "taskbar.own_look", picks.collect(), cx);
        aside(self.text(&format!("taskbar.{group}.title")), picker)
    }

    pub fn bar_slider(
        &self,
        range: &Range,
        value: fn(&mut BarStyle) -> &mut u32,
        cx: &mut Context<Self>,
    ) -> Div {
        self.held_slider(range, value, cx)
    }

    pub fn held_slider<S: Held + Clone>(
        &self,
        range: &Range,
        value: fn(&mut S) -> &mut u32,
        cx: &mut Context<Self>,
    ) -> Div {
        row(self.text(&format!("taskbar.{}", range.id)), self.held_slide(range, value, cx).flex_1())
    }

    pub fn held_slide<S: Held + Clone>(
        &self,
        range: &Range,
        value: fn(&mut S) -> &mut u32,
        cx: &mut Context<Self>,
    ) -> Div {
        let Range { id, from, to, step, unit } = *range;
        let used = *value(&mut S::of(&self.settings.taskbar).clone());
        let label = self.text(&format!("taskbar.{id}"));
        let slider = slider(
            id,
            label,
            ((to - from) / step + 1) as usize,
            (used.clamp(from, to) - from).div_euclid(step) as usize,
            highlight_color(),
            cx.listener(move |this, place: &usize, _, cx| {
                let wanted = from + *place as u32 * step;
                this.change_held(|held| *value(held) = wanted, cx);
            }),
        );
        let shown = match unit {
            "percent" => self.counted_text("system.percent", used as usize),
            _ => format!("{used} {unit}").into(),
        };
        let number = div()
            .w(font_size(56.))
            .flex_shrink_0()
            .text_right()
            .text_size(font_size(13.))
            .whitespace_nowrap()
            .child(shown);
        div().flex().items_center().min_w_0().gap(px(14.)).child(slider.flex_1()).child(number)
    }

    pub fn bar_switch(
        &self,
        name: &'static str,
        value: fn(&mut BarStyle) -> &mut bool,
        cx: &mut Context<Self>,
    ) -> Div {
        self.held_switch(name, value, cx)
    }

    pub fn held_switch<S: Held + Clone>(
        &self,
        name: &'static str,
        value: fn(&mut S) -> &mut bool,
        cx: &mut Context<Self>,
    ) -> Div {
        let is_on = *value(&mut S::of(&self.settings.taskbar).clone());
        let change = move |this: &mut Self, is_on, cx: &mut Context<Self>| {
            this.change_held(|held| *value(held) = is_on, cx);
        };
        self.switch_row(name, is_on, change, cx)
    }

    pub fn switch_row(
        &self,
        name: &'static str,
        is_on: bool,
        change: impl Fn(&mut Self, bool, &mut Context<Self>) + 'static,
        cx: &mut Context<Self>,
    ) -> Div {
        let text = self.text(&format!("taskbar.{name}"));
        let switch = switch(name, is_on, text.clone())
            .on_click(cx.listener(move |this, _, _, cx| change(this, !is_on, cx)));
        div()
            .flex()
            .items_center()
            .justify_between()
            .gap(px(14.))
            .min_h(px(28.))
            .child(muted(13.5).flex_1().min_w_0().child(text))
            .child(switch)
    }

    pub fn hue_button(&self, hue: Hue, name: &str, cx: &mut Context<Self>) -> Stateful<Div> {
        let color = hue.of(&self.settings.taskbar);
        let is_open = self.bar.picked == Some(hue);
        let text = self.text(&format!("taskbar.{name}"));
        div()
            .id(("hue", hue as usize))
            .role(Role::Button)
            .aria_label(text.clone())
            .tab_index(0)
            .flex()
            .items_center()
            .gap(px(8.))
            .h(px(30.))
            .px(px(9.))
            .rounded(corner_size(7.))
            .border_1()
            .border_color(if is_open { rgb(highlight_color()).into() } else { line_color() })
            .bg(faded(tone(0x2b2c31), 0xc0))
            .text_size(font_size(12.8))
            .cursor_pointer()
            .hover(|style| style.bg(rgb(tone(0x3a3b41))))
            .focus_visible(|style| style.border_color(rgb(text_color())))
            .child(div().size(px(17.)).rounded(px(4.)).bg(rgb(color)))
            .child(text)
            .child(div().text_color(rgb(muted_color())).child(Color::from(color).hex()))
            .on_click(cx.listener(move |this, _, _, cx| this.pick_hue(hue, cx)))
    }

    pub fn hue_card(&self, wanted: &[Hue], cx: &mut Context<Self>) -> Option<Arriving<Div>> {
        let hue = self.bar.picked.filter(|hue| wanted.contains(hue))?;
        let used = hue.of(&self.settings.taskbar);
        let ready = [0x141216, 0x2a1f24, 0xb76e79, 0xe5a79b, 0x8b5cf6, 0x3f7fe0, 0x2f9c7c, 0xe0a53a, 0xffffff];
        let known = self.settings.taskbar.colors.iter().copied().filter(|color| !ready.contains(color));
        let colors: Vec<_> = known.chain(ready).collect();
        let colors = colors.into_iter().enumerate().map(|(place, color)| {
            div()
                .id(("color", place))
                .role(Role::Button)
                .aria_label(Color::from(color).hex())
                .tab_index(0)
                .size(px(24.))
                .rounded_full()
                .border_2()
                .border_color(if color == used { rgb(text_color()).into() } else { line_color() })
                .bg(rgb(color))
                .cursor_pointer()
                .focus_visible(|style| style.border_color(rgb(text_color())))
                .on_click(cx.listener(move |this, _, _, cx| this.choose_hue(hue, color, cx)))
        });
        let colors: Vec<_> = colors.collect();
        let done = button("finish_hue", ButtonKind::Primary, None, self.text("button.done"))
            .on_click(cx.listener(|this, _, _, cx| this.finish_hue(cx)));
        let side = div()
            .flex()
            .flex_col()
            .flex_1()
            .min_w_0()
            .gap(px(12.))
            .child(div().flex().flex_wrap().gap(px(8.)).children(colors))
            .child(div().w(px(190.)).child(self.bar.color_text.clone()))
            .child(div().flex().child(done));
        let card = div()
            .flex()
            .gap(px(18.))
            .p(px(14.))
            .rounded(corner_size(10.))
            .border_1()
            .border_color(line_color())
            .bg(shade(0x0a))
            .child(div().w(px(260.)).flex_shrink_0().child(self.bar.chooser.clone()))
            .child(side);
        Some(arrive(("hue_card", hue as usize), [0., 6.], card))
    }
}
