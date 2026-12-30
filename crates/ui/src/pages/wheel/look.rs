use crate::main_window::MainWindow;
use crate::style::*;
use crate::wheel::{LARGEST, LARGEST_CENTER, SLICE_COUNTS, SMALLEST, SMALLEST_CENTER};
use gpui::prelude::*;
use gpui::*;

const STEP: usize = 5;
const COLORS: [u32; 5] = [0xff6616, 0xff8a05, 0x8b34dc, 0x23bc89, 0x0fd4fe];
const BEHAVIOR_WIDTH: f32 = 286.;
const VALUE_WIDTH: f32 = 48.;
const NARROW: f32 = 1240.;

impl MainWindow {
    pub fn wheel_look(&self, window: &Window, cx: &mut Context<Self>) -> Div {
        let is_narrow = window.viewport_size().width < px(NARROW);
        let wide = format!("{} px", (2. * self.wheel.draft.radius()).round());
        let written = div().w(px(VALUE_WIDTH)).flex_shrink_0().child(self.wheel.size.clone());
        let size = beside(self.size_slider(cx), written);
        let clearness = self.counted_text("system.percent", self.theme.draft.clearness as usize);
        let clearness = if is_narrow {
            in_middle(self.clearness_slider(cx))
        } else {
            beside(self.clearness_slider(cx), value_box(clearness))
        };
        let dot = if is_narrow { 16. } else { 26. };
        let wide = (!is_narrow).then(|| wide.into());
        let columns = [
            (164., [
                self.look_part("wheel.accent", None, self.accents(dot, cx)),
                self.look_part("wheel.size", wide, size),
            ]),
            (136., [
                self.look_part("theme.glass", None, in_middle(self.glass_slider(cx))),
                self.look_part("theme.glow_strength", None, in_middle(self.glow_slider(cx))),
            ]),
            (136., [
                self.look_part("theme.clearness", None, clearness),
                self.look_part("wheel.center", None, in_middle(self.center_slider(cx))),
            ]),
        ];
        let columns = columns.map(|(width, parts)| {
            div()
                .flex()
                .flex_col()
                .flex_1()
                .flex_basis(px(width))
                .min_w_0()
                .gap(px(3.))
                .children(parts)
        });
        let look = div()
            .flex()
            .flex_col()
            .flex_1()
            .min_w_0()
            .child(title(14.5, self.text("wheel.preview")).h(px(23.)).truncate())
            .child(div().flex().gap(px(if is_narrow { 12. } else { 24. })).mt(px(7.)).children(columns));
        panel()
            .flex()
            .flex_1()
            .min_w_0()
            .pt(px(14.))
            .px(px(16.))
            .child(look)
            .child(
                div()
                    .flex_shrink_0()
                    .w(px(1.))
                    .h(px(120.))
                    .ml(px(22.))
                    .mr(px(21.))
                    .bg(rgb(tone(0x4b4a4f))),
            )
            .child(self.wheel_behavior(cx))
    }

    fn wheel_behavior(&self, cx: &mut Context<Self>) -> Div {
        let speeds = self.wheel_speeds(cx);
        let opening = self.opening_picker(cx);
        let ordering = self.wheel.ordering;
        let order = self.text("wheel.order");
        let order = switch("order", ordering, order.clone()).on_click(cx.listener(|this, _, _, cx| {
            this.wheel.ordering = !this.wheel.ordering;
            cx.notify();
        }));
        let order = div()
            .flex()
            .min_w_0()
            .items_center()
            .gap(px(12.))
            .child(muted(13.).min_w_0().truncate().child(self.text("wheel.order")))
            .child(order);
        let reset = button("reset_slices", ButtonKind::Plain, None, self.text("wheel.reset_slices"))
            .h(px(26.))
            .text_size(font_size(12.8))
            .on_click(cx.listener(|this, _, _, cx| this.reset_slices(cx)));
        div()
            .flex()
            .flex_col()
            .flex_shrink_0()
            .w(px(BEHAVIOR_WIDTH))
            .child(title(14.5, self.text("wheel.behavior")).h(px(23.)).truncate())
            .child(
                div()
                    .flex()
                    .gap(px(25.))
                    .mt(px(7.))
                    .child(self.look_part("wheel.slices", None, self.slice_counts(cx)).flex_shrink_0())
                    .child(look_part(self.text("wheel.animation"), Some(opening), speeds).flex_1()),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .gap(px(10.))
                    .mt(px(14.))
                    .child(order)
                    .child(reset),
            )
    }

    fn size_slider(&self, cx: &mut Context<Self>) -> Stateful<Div> {
        let step = (self.wheel.draft.size - SMALLEST + STEP / 2) / STEP;
        slider(
            "size",
            self.text("wheel.size"),
            (LARGEST - SMALLEST) / STEP + 1,
            step,
            highlight_color(),
            cx.listener(|this, step: &usize, _, cx| {
                let size = SMALLEST + step * STEP;
                this.change_wheel(|draft| draft.size = size, cx);
            }),
        )
    }

    fn center_slider(&self, cx: &mut Context<Self>) -> Stateful<Div> {
        let step = (self.wheel.draft.center - SMALLEST_CENTER + STEP / 2) / STEP;
        slider(
            "center",
            self.text("wheel.center"),
            (LARGEST_CENTER - SMALLEST_CENTER) / STEP + 1,
            step,
            highlight_color(),
            cx.listener(|this, step: &usize, _, cx| {
                let center = SMALLEST_CENTER + step * STEP;
                this.change_wheel(|draft| draft.center = center, cx);
            }),
        )
    }

    fn look_part(
        &self,
        name: &str,
        value: Option<SharedString>,
        control: impl IntoElement,
    ) -> Div {
        let value = value.map(|value| {
            div().flex_shrink_0().text_size(font_size(12.8)).child(value)
        });
        look_part(self.text(name), value, control)
    }

    fn accents(&self, side: f32, cx: &mut Context<Self>) -> Div {
        let chosen = self.theme.draft.accent;
        let (first, first_glow) = self.theme.draft.base.colors();
        let colors = [first].into_iter().chain(COLORS).enumerate().map(|(index, color)| {
            let name = self.text(&format!("wheel.colors.{index}"));
            div()
                .id(("accent", index))
                .role(Role::Button)
                .aria_label(name)
                .tab_index(0)
                .flex()
                .items_center()
                .justify_center()
                .size(px(side))
                .rounded_full()
                .border_1()
                .border_color(if chosen == color { rgba(0xffe9e4c0).into() } else { transparent_black() })
                .cursor_pointer()
                .focus_visible(|style| style.border_color(rgb(text_color())))
                .child(div().size(px(side - 6.)).rounded_full().bg(rgb(color)))
                .when(chosen == color, |choice| choice.shadow(glow(color, 0x70, 9.)))
                .on_click(cx.listener(move |this, _, _, cx| {
                    let glow = if index == 0 { first_glow } else { color };
                    this.change_theme(|theme| (theme.accent, theme.glow) = (color, glow), cx);
                }))
        });
        div().flex().h(px(29.)).items_center().gap(px(2.)).ml(px(-1.)).children(colors)
    }

    fn slice_counts(&self, cx: &mut Context<Self>) -> Div {
        let chosen = self.wheel.draft.slices.len();
        segments().children(SLICE_COUNTS.into_iter().map(|count| {
            let text = count.to_string().into();
            sliding_segment("slice_counts", ("count", count), None, text, chosen == count, highlight_color())
                .px_0()
                .w(px(30.))
                .flex_none()
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.change_wheel(|draft| draft.set_slice_count(count), cx);
                }))
        }))
    }
}

fn look_part(name: SharedString, value: Option<Div>, control: impl IntoElement) -> Div {
    div()
        .flex()
        .flex_col()
        .min_w_0()
        .child(
            div()
                .flex()
                .items_center()
                .justify_between()
                .gap(px(6.))
                .h(px(20.))
                .child(muted(13.).min_w_0().truncate().child(name))
                .children(value),
        )
        .child(div().h(px(30.)).flex().flex_col().justify_center().child(control))
}

fn in_middle(slider: Stateful<Div>) -> Div {
    div().child(slider)
}

fn beside(slider: Stateful<Div>, value: Div) -> Div {
    div().flex().items_center().gap(px(8.)).child(slider.flex_1().min_w_0()).child(value)
}

fn value_box(text: SharedString) -> Div {
    div()
        .flex()
        .flex_shrink_0()
        .items_center()
        .justify_center()
        .w(px(VALUE_WIDTH))
        .h(px(24.))
        .rounded(corner_size(6.))
        .border_1()
        .border_color(rgb(tone(0x4d4d52)))
        .text_size(font_size(12.8))
        .child(text)
}
