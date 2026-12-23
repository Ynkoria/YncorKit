use crate::style::*;
use gpui::*;
use super::Calculator;

impl Calculator {
    pub fn history(&self, cx: &mut Context<Self>) -> Div {
        let empty = self.history.is_empty().then(|| self.text("calculator.no_history", cx));
        let rows = self.history.iter().enumerate().map(|(index, (sum, answer))| {
            let chosen = answer.clone();
            div()
                .id(index)
                .role(Role::Button)
                .aria_label(answer.clone())
                .flex()
                .flex_col()
                .px(px(12.))
                .py(px(7.))
                .rounded(corner_size(8.))
                .cursor_pointer()
                .hover(|style| style.bg(shade(0x14)))
                .child(faint(12.5).truncate().child(sum.clone()))
                .child(title(16., answer.clone()).truncate())
                .on_click(cx.listener(move |this, _, window, cx| {
                    this.write(&chosen, window, cx);
                }))
        });
        let rows: Vec<_> = rows.collect();
        div()
            .flex()
            .flex_col()
            .flex_shrink_0()
            .gap(px(2.))
            .pt(px(12.))
            .border_t_1()
            .border_color(line_color())
            .child(title(14., self.text("calculator.history", cx)).pb(px(6.)))
            .children(empty.map(|text| faint(13.).child(text)))
            .children(rows)
    }
}

pub fn faint(size: f32) -> Div {
    div().text_size(font_size(size)).text_color(rgb(muted_color()))
}
