use gpui::prelude::*;
use gpui::*;
use super::*;

pub fn menu_list(id: &'static str) -> Stateful<Div> {
    div()
        .id(id)
        .absolute()
        .occlude()
        .flex()
        .flex_col()
        .max_h(px(240.))
        .overflow_y_scroll()
        .p(px(5.))
        .rounded(corner_size(9.))
        .border_1()
        .border_color(rgb(tone(0x55545a)))
        .bg(rgb(tone(0x2e2c31)))
        .shadow_lg()
}

pub fn menu_row(id: impl Into<ElementId>, text: SharedString, chosen: bool) -> Stateful<Div> {
    div()
        .id(id)
        .role(Role::Button)
        .aria_label(text.clone())
        .tab_index(0)
        .flex_shrink_0()
        .px(px(10.))
        .py(px(6.))
        .rounded(corner_size(6.))
        .text_size(font_size(13.))
        .text_color(rgb(if chosen { highlight_color() } else { text_color() }))
        .truncate()
        .cursor_pointer()
        .hover(|style| style.bg(shade(0x18)))
        .focus_visible(|style| style.bg(shade(0x24)))
        .child(text)
}
