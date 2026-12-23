use crate::style::*;
use gpui::*;
use super::ColorPanel;
use yncorkit_colors::{Color, Rule, contrast, shades};

const READABLE: f32 = 4.5;
const LARGE: f32 = 3.;

impl ColorPanel {
    pub fn theory(&self, cx: &mut Context<Self>) -> Div {
        let shades = self.color_row("shade", &shades(self.color), cx);
        let rules = Rule::ALL.into_iter().filter(|(rule, _)| *rule != Rule::Monochrome);
        let rules = rules.map(|(rule, name)| {
            let colors = self.color_row(name, &rule.colors(self.color), cx);
            div()
                .flex()
                .items_center()
                .gap(px(8.))
                .child(muted(12.5).w(px(112.)).child(self.text(&format!("colors.{name}"), cx)))
                .child(colors.flex_1())
        });
        let rules: Vec<_> = rules.collect();
        div()
            .flex()
            .flex_col()
            .gap(px(8.))
            .child(muted(12.5).child(self.text("colors.shades", cx)))
            .child(shades)
            .children(rules)
            .child(self.contrasts(cx))
    }

    fn color_row(&self, id: &'static str, colors: &[Color], cx: &mut Context<Self>) -> Div {
        let colors = colors.iter().enumerate();
        let colors = colors.map(|(index, color)| self.swatch((id, index), *color, cx).flex_1().h(px(28.)));
        div().flex().gap(px(2.)).children(colors.collect::<Vec<_>>())
    }

    fn contrasts(&self, cx: &App) -> Div {
        let samples = [(0xffffff, "on_white"), (0x000000, "on_black")].map(|(back, name)| {
            let ratio = contrast(self.color, Color::from(back));
            let grade = match ratio {
                ratio if ratio >= READABLE => "readable",
                ratio if ratio >= LARGE => "large_only",
                _ => "unreadable",
            };
            div()
                .flex()
                .flex_col()
                .flex_1()
                .p(px(8.))
                .rounded(corner_size(8.))
                .bg(rgb(back))
                .text_color(rgb(self.color.number()))
                .child(title(14., self.text(&format!("colors.{name}"), cx)))
                .child(
                    div()
                        .text_size(font_size(11.5))
                        .text_color(rgb(if back == 0 { 0xffffff } else { 0x000000 }))
                        .child(format!("{ratio:.1}:1 • {}", self.text(&format!("colors.{grade}"), cx))),
                )
        });
        div().flex().gap(px(8.)).children(samples)
    }
}
