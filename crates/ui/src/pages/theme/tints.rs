use crate::main_window::{MainWindow, Tint};
use crate::style::*;
use gpui::prelude::*;
use gpui::*;
use super::at;
use yncorkit_colors::Color;

const LABEL_WIDTH: f32 = 142.;

impl MainWindow {
    pub fn tint_rows(&self, cx: &mut Context<Self>) -> [Div; 3] {
        let draft = &self.theme.draft;
        let row = |name, colors: [u32; 6], used, tint, cx: &mut Context<Self>| {
            let custom = draft.custom.iter().copied().filter(|color| !colors.contains(color));
            let swatches: Vec<_> = colors
                .into_iter()
                .chain(custom)
                .enumerate()
                .map(|(index, color)| self.tint(index, color, color == used, tint, cx))
                .collect();
            div()
                .flex()
                .items_center()
                .child(muted(13.5).w(px(LABEL_WIDTH)).child(self.text(name)))
                .children(swatches)
        };
        let accents = row("theme.accent", draft.accents(), draft.accent, Tint::Accent, cx);
        let glows = row("theme.glow", draft.glows(), draft.glow, Tint::Glow, cx);
        [
            at(279., 28.).child(accents),
            at(309., 28.).child(glows),
            at(345., 28.).child(self.color_boxes(cx)),
        ]
    }

    pub fn tint(
        &self,
        index: usize,
        color: u32,
        is_used: bool,
        tint: Tint,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        let dot = div().size(px(20.)).rounded_full();
        let (name, dot) = match tint {
            Tint::Accent => ("accent", dot.bg(rgb(color))),
            Tint::Glow => (
                "glow",
                dot.border_2()
                    .border_color(rgb(color))
                    .bg(faded(color, 0x28))
                    .shadow(glow(color, 0x50, 6.)),
            ),
        };
        div()
            .id((name, index))
            .role(Role::Button)
            .aria_label(Color::from(color).hex())
            .aria_toggled(if is_used { Toggled::True } else { Toggled::False })
            .tab_index(0)
            .flex()
            .flex_shrink_0()
            .items_center()
            .justify_center()
            .size(px(26.))
            .mr(px(2.8))
            .rounded_full()
            .border(px(1.4))
            .border_color(transparent_black())
            .cursor_pointer()
            .focus_visible(|style| style.border_color(rgb(text_color())))
            .when(is_used, |choice| choice.border_color(rgb(mix(color, text_color(), 0.45))))
            .child(dot)
            .on_click(cx.listener(move |this, _, _, cx| {
                this.change_theme(
                    |theme| match tint {
                        Tint::Accent => theme.accent = color,
                        Tint::Glow => theme.glow = color,
                    },
                    cx,
                );
            }))
    }

    fn color_boxes(&self, cx: &mut Context<Self>) -> Div {
        let color = Color::from(self.theme.draft.accent);
        let numbers = format!("{}, {}, {}", color.red, color.green, color.blue);
        let copy_box = |name: &'static str, sample: Option<Div>, text: String, width| {
            let shown = match self.theme.copied {
                Some(copied) if copied == name => self.text("wheel.copied"),
                _ => text.clone().into(),
            };
            field(name, sample, shown).w(px(width)).on_click(cx.listener(move |this, _, _, cx| {
                this.copy_color(name, text.clone(), cx);
            }))
        };
        let sample = div().size(px(17.)).rounded(px(3.)).bg(rgb(color.number()));
        let hex = copy_box("hex", Some(sample), color.hex(), 97.5);
        let numbers = copy_box("numbers", None, numbers, 90.);
        let plus = icon!("add").size(px(12.)).text_color(rgb(highlight_color()));
        let add = field("add_color", Some(div().child(plus)), self.text("theme.add_color"))
            .px(px(11.))
            .ml(px(4.))
            .on_click(cx.listener(|this, _, window, cx| this.open_custom_color(window, cx)));
        div().flex().gap(px(7.5)).child(hex).child(numbers).child(add)
    }
}

pub fn field(id: &'static str, sign: Option<Div>, text: SharedString) -> Stateful<Div> {
    div()
        .id(id)
        .role(Role::Button)
        .aria_label(text.clone())
        .tab_index(0)
        .flex()
        .flex_shrink_0()
        .items_center()
        .gap(px(7.))
        .h(px(28.))
        .px(px(7.))
        .rounded(corner_size(6.))
        .border_1()
        .border_color(rgb(tone(0x4a4b50)))
        .bg(faded(tone(0x2b2c31), 0xc0))
        .text_size(font_size(13.2))
        .whitespace_nowrap()
        .cursor_pointer()
        .hover(|style| style.bg(rgb(tone(0x3a3b41))))
        .focus_visible(|style| style.border_color(rgb(text_color())))
        .children(sign)
        .child(text)
}
