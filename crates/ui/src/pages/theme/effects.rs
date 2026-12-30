use crate::main_window::MainWindow;
use crate::style::*;
use gpui::*;
use super::at;

type Value = fn(&mut Theme) -> &mut u32;

const LABEL_WIDTH: f32 = 236.;

impl MainWindow {
    pub fn effects(&self, cx: &mut Context<Self>) -> [Div; 4] {
        let draft = &self.theme.draft;
        let percent = |value: u32| self.counted_text("system.percent", value as usize);
        let corner = self.counted_text("theme.pixels", draft.corner as usize);
        let rows: [(&str, SharedString, Stateful<Div>); 4] = [
            ("glass", percent(draft.glass), self.glass_slider(cx)),
            ("clearness", percent(draft.clearness), self.clearness_slider(cx)),
            (
                "corner",
                corner,
                self.theme_slider("corner", MAX_CORNER, 1, |theme| &mut theme.corner, cx),
            ),
            (
                "glow_strength",
                percent(draft.glow_strength),
                self.glow_slider(cx),
            ),
        ];
        let mut middle = 435. - 28.8;
        rows.map(|(name, value, slider)| {
            middle += 28.8;
            at(middle - 12., 24.)
                .child(
                    muted(13.5)
                        .w(px(LABEL_WIDTH))
                        .flex_shrink_0()
                        .truncate()
                        .child(self.text(&format!("theme.{name}"))),
                )
                .child(slider.flex_1())
                .child(
                    div()
                        .w(font_size(41.))
                        .flex_shrink_0()
                        .text_right()
                        .text_size(font_size(13.5))
                        .whitespace_nowrap()
                        .child(value),
                )
        })
    }

    pub fn glass_slider(&self, cx: &mut Context<Self>) -> Stateful<Div> {
        self.theme_slider("glass", 100, PERCENT_STEP, |theme| &mut theme.glass, cx)
    }

    pub fn clearness_slider(&self, cx: &mut Context<Self>) -> Stateful<Div> {
        self.theme_slider("clearness", 100, PERCENT_STEP, |theme| &mut theme.clearness, cx)
    }

    pub fn glow_slider(&self, cx: &mut Context<Self>) -> Stateful<Div> {
        self.theme_slider("glow_strength", 100, PERCENT_STEP, |theme| &mut theme.glow_strength, cx)
    }

    fn theme_slider(
        &self,
        name: &'static str,
        most: u32,
        step: u32,
        value: Value,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        let used = *value(&mut self.theme.draft.clone());
        slider(
            name,
            self.text(&format!("theme.{name}")),
            (most / step + 1) as usize,
            (used / step) as usize,
            highlight_color(),
            cx.listener(move |this, place: &usize, _, cx| {
                let chosen = *place as u32 * step;
                this.change_theme(|theme| *value(theme) = chosen, cx);
            }),
        )
    }
}
