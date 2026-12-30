use gpui::*;
use super::*;

struct Hint(SharedString);

impl Render for Hint {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div()
            .mt(px(6.))
            .px(px(9.))
            .py(px(5.))
            .rounded(corner_size(6.))
            .border_1()
            .border_color(rgb(tone(0x55545a)))
            .bg(rgb(tone(0x2e2c31)))
            .font(app_font())
            .text_size(font_size(12.))
            .text_color(rgb(text_color()))
            .child(self.0.clone())
    }
}

pub fn hint(text: SharedString, cx: &mut App) -> AnyView {
    cx.new(|_| Hint(text)).into()
}
