use crate::main_window::MainWindow;
use crate::style::*;
use gpui::prelude::*;
use gpui::*;
use yncorkit_scan::Period;

impl MainWindow {
    pub fn period_picker(&self, cx: &mut Context<Self>) -> Div {
        let choices = Period::EVERY.map(|period| self.period_choice(period, cx));
        div()
            .flex()
            .flex_shrink_0()
            .gap(px(2.))
            .p(px(2.))
            .rounded(corner_size(7.))
            .border_1()
            .border_color(line_color())
            .children(choices)
    }

    fn period_choice(&self, period: Period, cx: &mut Context<Self>) -> Stateful<Div> {
        let selected = self.settings.period == period;
        let text = self.text(&format!("period.{}", period.name()));
        div()
            .id(period.name())
            .role(Role::RadioButton)
            .aria_label(text.clone())
            .tab_index(0)
            .px(px(10.))
            .py(px(2.))
            .rounded(corner_size(5.))
            .border_1()
            .border_color(transparent_black())
            .text_size(font_size(12.5))
            .text_color(rgb(if selected { text_color() } else { muted_color() }))
            .cursor_pointer()
            .when(selected, |choice| choice.bg(shade(0x1c)))
            .hover(|style| style.text_color(rgb(text_color())))
            .focus_visible(|style| style.border_color(rgb(accent_color())))
            .child(text)
            .on_click(cx.listener(move |this, _, _, cx| this.choose_period(period, cx)))
    }

    fn choose_period(&mut self, period: Period, cx: &mut Context<Self>) {
        if self.settings.period != period {
            self.settings.period = period;
            self.save_settings(cx);
            self.start_scan(cx);
        }
    }
}
