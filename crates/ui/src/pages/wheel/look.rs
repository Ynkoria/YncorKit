use crate::main_window::MainWindow;
use crate::style::*;
use crate::wheel::{LARGEST, SLICE_COUNTS, SMALLEST};
use gpui::prelude::*;
use gpui::*;

const SIZE_STEP: usize = 5;
const COLORS: [u32; 5] = [0xff6616, 0xff5805, 0x8b34dc, 0x23bc89, 0x0fd4fe];

impl MainWindow {
    pub fn wheel_look(&self, cx: &mut Context<Self>) -> Div {
        let clearness = self.clearness_slider(cx);
        let glass = self.glass_slider(cx);
        let size = self.size_slider("size", cx);
        let sliders = div().flex().flex_col().child(clearness).child(size);
        let parts = [
            self.look_part("wheel.accent", self.accents(cx)).flex_shrink_0(),
            self.look_part("theme.glass", glass.mt(px(5.5))).flex_basis(px(135.)),
            self.look_part("wheel.clearness_and_size", sliders.mt(px(-3.5))).flex_basis(px(157.)),
            self.look_part("wheel.slices", self.slice_counts(cx)).flex_shrink_0(),
            self.look_part("wheel.animation", self.motions(&[Motion::Fast, Motion::Smooth], true, cx)).flex_shrink_0(),
        ];
        panel()
            .flex_1()
            .min_w_0()
            .pt(px(13.))
            .px(px(16.))
            .child(title(14.5, self.text("wheel.look")))
            .child(div().flex().justify_between().gap(px(18.)).mt(px(6.)).children(parts))
    }

    pub fn wheel_size(&self, cx: &mut Context<Self>) -> Div {
        let wide = (2. * self.wheel.draft.radius()).round();
        let written = div()
            .flex()
            .items_center()
            .gap(px(6.))
            .child(div().w(px(50.)).child(self.wheel.size.clone()))
            .child(muted(13.5).child("%"));
        let heading = div()
            .flex()
            .items_center()
            .justify_between()
            .child(title(13.5, self.text("wheel.size")).whitespace_nowrap())
            .child(muted(12.5).whitespace_nowrap().child(format!("{wide} px")));
        div()
            .flex()
            .flex_col()
            .gap(px(5.))
            .w(px(172.))
            .child(heading)
            .child(self.size_slider("wheel_size", cx))
            .child(written)
    }

    fn size_slider(&self, id: &'static str, cx: &mut Context<Self>) -> Stateful<Div> {
        let step = (self.wheel.draft.size - SMALLEST + SIZE_STEP / 2) / SIZE_STEP;
        slider(
            id,
            self.text("wheel.size"),
            (LARGEST - SMALLEST) / SIZE_STEP + 1,
            step,
            highlight_color(),
            cx.listener(|this, step: &usize, _, cx| {
                let size = SMALLEST + step * SIZE_STEP;
                this.change_wheel(|draft| draft.size = size, cx);
            }),
        )
    }

    fn look_part(&self, name: &str, control: impl IntoElement) -> Div {
        div()
            .flex()
            .flex_col()
            .min_w_0()
            .gap(px(6.))
            .child(muted(13.).whitespace_nowrap().child(self.text(name)))
            .child(control)
    }

    fn accents(&self, cx: &mut Context<Self>) -> Div {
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
                .size(px(26.))
                .rounded_full()
                .border_1()
                .border_color(if chosen == color { rgba(0xffe9e4c0).into() } else { transparent_black() })
                .cursor_pointer()
                .focus_visible(|style| style.border_color(rgb(text_color())))
                .child(div().size(px(20.)).rounded_full().bg(rgb(color)))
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
        let color = highlight_color();
        let counts = SLICE_COUNTS.into_iter().map(|count| {
            let is_chosen = chosen == count;
            segment(("count", count), None, count.to_string().into(), is_chosen, color)
                .m_0()
                .px_0()
                .size(px(28.))
                .flex_none()
                .rounded(corner_size(7.))
                .when(!is_chosen, |choice| choice.border_color(rgb(tone(0x4a4b50))))
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.change_wheel(|draft| draft.set_slice_count(count), cx);
                }))
        });
        div().flex().gap(px(7.)).children(counts)
    }
}
